mod appearance;
mod argument_error;
mod browser;
mod completions;
mod configuration;
mod downloads;
mod help;
mod jobs;
mod library;
mod links;
mod profile_cli;
mod profile_control_tui;
mod queues;
mod schedule;
mod storage;
mod storage_usage;
mod tool_cli;
mod tui;

use clap::{Args as ClapArgs, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use liquid_protocol::{
    Command, GlobalLimits, Job, JobState, PROTOCOL_VERSION, Reply, StartMode, TransferMode,
    TransferPolicy, Uuid, client::Client, normalize_sha256,
};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
    time::Duration,
};

pub use liquid_i18n::Locale as Language;

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ModeArg {
    Auto,
    Sequential,
    Manual,
}
impl From<ModeArg> for TransferMode {
    fn from(mode: ModeArg) -> Self {
        match mode {
            ModeArg::Auto => Self::Auto,
            ModeArg::Sequential => Self::Sequential,
            ModeArg::Manual => Self::Manual,
        }
    }
}

#[derive(Clone, Debug, Default, ClapArgs)]
struct PolicyArgs {
    #[arg(
        long,
        value_enum,
        help = "Modo: auto mide; sequential usa un flujo; manual solicita hasta el techo"
    )]
    mode: Option<ModeArg>,
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=64), help = "Techo de flujos, no concurrencia garantizada")]
    max_streams: Option<u16>,
    #[arg(long, value_parser = clap::value_parser!(u64).range(0..=1_099_511_627_776), help = "Bytes útiles/s; 0 elimina el límite del trabajo")]
    rate: Option<u64>,
    #[arg(
        long,
        conflicts_with = "mode",
        help = "Heredar modo de la receta actual"
    )]
    inherit_mode: bool,
    #[arg(long, conflicts_with = "max_streams", help = "Heredar techo de flujos")]
    inherit_streams: bool,
    #[arg(
        long,
        conflicts_with = "rate",
        help = "Heredar límite; distinto de --rate 0 (sin límite explícito)"
    )]
    inherit_rate: bool,
}
impl PolicyArgs {
    fn fields(&self) -> liquid_protocol::options::PolicyOverrides {
        use liquid_protocol::options::{Override, PolicyOverrides};
        PolicyOverrides {
            mode: self
                .mode
                .map_or(Override::Inherit, |v| Override::Set(v.into())),
            max_streams: self.max_streams.map_or(Override::Inherit, Override::Set),
            bytes_per_second: self
                .rate
                .map_or(Override::Inherit, |v| Override::Set((v != 0).then_some(v))),
        }
    }
    fn patch(&self) -> liquid_protocol::options::PolicyPatch {
        use liquid_protocol::options::{Override, PolicyPatch};
        PolicyPatch {
            mode: self
                .mode
                .map(|v| Override::Set(v.into()))
                .or(self.inherit_mode.then_some(Override::Inherit)),
            max_streams: self
                .max_streams
                .map(Override::Set)
                .or(self.inherit_streams.then_some(Override::Inherit)),
            bytes_per_second: self
                .rate
                .map(|v| Override::Set((v != 0).then_some(v)))
                .or(self.inherit_rate.then_some(Override::Inherit)),
        }
    }
    fn has_changes(&self) -> bool {
        self.mode.is_some()
            || self.max_streams.is_some()
            || self.rate.is_some()
            || self.inherit_mode
            || self.inherit_streams
            || self.inherit_rate
    }
    fn apply(&self, mut policy: TransferPolicy) -> TransferPolicy {
        if let Some(mode) = self.mode {
            policy.mode = mode.into();
        }
        if let Some(streams) = self.max_streams {
            policy.max_streams = streams;
        }
        if let Some(rate) = self.rate {
            policy.bytes_per_second = (rate != 0).then_some(rate);
        }
        policy
    }
}

#[derive(Clone, Debug, Default, ClapArgs)]
struct LimitsArgs {
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=64), help = "Trabajos activos del perfil; valor inicial 4")]
    active_jobs: Option<u16>,
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=64))]
    global_streams: Option<u16>,
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=64))]
    host_streams: Option<u16>,
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=64))]
    volume_writers: Option<u16>,
    #[arg(long, value_parser = clap::value_parser!(u64).range(0..=1_099_511_627_776), help = "Bytes/s globales; 0 elimina el límite")]
    global_rate: Option<u64>,
    #[arg(long, value_parser = clap::value_parser!(u64).range(0..=1_099_511_627_776), help = "Bytes/s por host; 0 elimina el límite")]
    host_rate: Option<u64>,
}
impl LimitsArgs {
    fn apply(&self, mut limits: GlobalLimits) -> GlobalLimits {
        if let Some(value) = self.active_jobs {
            limits.active_jobs = value;
        }
        if let Some(value) = self.global_streams {
            limits.global_streams = value;
        }
        if let Some(value) = self.host_streams {
            limits.host_streams = value;
        }
        if let Some(value) = self.volume_writers {
            limits.volume_writers = value;
        }
        if let Some(value) = self.global_rate {
            limits.global_bytes_per_second = (value != 0).then_some(value);
        }
        if let Some(value) = self.host_rate {
            limits.host_bytes_per_second = (value != 0).then_some(value);
        }
        limits
    }
}
#[derive(Subcommand)]
enum LimitsAction {
    Show,
    Set {
        #[command(flatten)]
        changes: LimitsArgs,
    },
}

#[derive(Subcommand)]
enum ProfileControlAction {
    /// Consultar admisión, barreras y resultado de la última operación del perfil.
    Show,
    /// Pausar transferencias activas y bloquear nuevos inicios; no inicia trabajos Held.
    Pause {
        #[arg(
            long,
            requires = "revision",
            help = "UUID de esta intención; reutiliza también --revision al reconciliar una respuesta perdida"
        )]
        request_id: Option<Uuid>,
        #[arg(
            long,
            help = "Revisión observada del control del perfil; si se omite se consulta una vez"
        )]
        revision: Option<u64>,
    },
    /// Abrir admisión y reanudar sólo la cohorte recuperable de la pausa global.
    Continue {
        #[arg(
            long,
            requires = "revision",
            help = "UUID de esta intención; reutiliza también --revision al reconciliar una respuesta perdida"
        )]
        request_id: Option<Uuid>,
        #[arg(
            long,
            help = "Revisión observada del control del perfil; si se omite se consulta una vez"
        )]
        revision: Option<u64>,
    },
}

#[derive(Parser)]
#[command(
    name = "liquid",
    version,
    about = "Liquid — descargas controladas por un daemon local",
    after_help = "Salir de la TUI o interrumpir --wait desconecta el cliente; no cancela el trabajo.\nExit codes: 0 éxito, 1 fallo, 2 argumentos, 3 intervención, 4 daemon/protocolo, 5 timeout."
)]
struct Args {
    #[arg(long, global = true, default_value = "default")]
    profile: String,
    #[arg(long, global = true, value_enum, default_value = "es")]
    lang: Language,
    #[arg(
        long,
        global = true,
        help = "Salida JSON versionada; sin progreso en stdout"
    )]
    json: bool,
    #[arg(
        long,
        global = true,
        help = "Desactivar colores (también respeta NO_COLOR)"
    )]
    no_color: bool,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    #[command(flatten)]
    Tools(tool_cli::Invocation),
    /// Consultar la integración local del navegador.
    Browser {
        #[command(subcommand)]
        action: browser::Action,
    },
    /// Write a static shell completion script to standard output.
    Completions {
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Horario semanal del perfil, con vista previa y activación explícitas.
    Schedule {
        #[command(subcommand)]
        action: schedule::Action,
    },
    /// Pausa global durable del perfil, separada de las recetas de transferencia.
    ProfileControl {
        #[command(subcommand)]
        action: ProfileControlAction,
    },
    /// Catálogo completo paginado, independiente de los trabajos residentes de list.
    Jobs {
        #[command(subcommand)]
        action: jobs::Action,
    },
    /// Biblioteca e historial paginados; abrir, localizar y retirar registros son acciones explícitas.
    Library {
        #[command(subcommand)]
        action: library::Action,
    },
    /// Recetas reutilizables de transferencia; editar no modifica trabajos aceptados.
    Profiles {
        #[command(subcommand)]
        action: configuration::ProfileAction,
    },
    /// Valores de transferencia heredables, separados de los límites agregados.
    TransferDefaults {
        #[command(subcommand)]
        action: configuration::DefaultsAction,
    },
    /// Previsualizar o reaplicar campos de un trabajo detenido con sello de configuración.
    Options {
        #[command(subcommand)]
        action: configuration::OptionsAction,
    },
    /// Colas del perfil: configuración, admisión y pertenencia de trabajos detenidos.
    Queues {
        #[command(subcommand)]
        action: queues::Action,
    },
    /// Preparar, revisar y aceptar lotes durables sin edición de configuración.
    Links {
        #[command(subcommand)]
        action: links::Action,
    },
    /// Añadir una URL HTTP/HTTPS. La respuesta confirma aceptación durable.
    Add {
        url: String,
        #[arg(
            long,
            short = 'o',
            value_hint = clap::ValueHint::FilePath,
            required_unless_present = "inherit_name",
            conflicts_with = "inherit_name",
            help = "Ruta del archivo de destino; no se sobrescribe"
        )]
        output: Option<PathBuf>,
        #[arg(
            long,
            help = "Cola por UUID; cada flag personaliza sólo su campo y los restantes heredan"
        )]
        queue: Option<Uuid>,
        #[arg(
            long,
            requires = "queue",
            help = "Revisión de primera aceptación; explícita se envía sin buscar la cola. Si se omite se observa para reconciliar también claves históricas"
        )]
        queue_revision: Option<u64>,
        #[arg(
            long,
            requires = "queue",
            help = "Nombre de archivo dentro de la carpeta heredada; no una ruta"
        )]
        inherit_name: Option<String>,
        #[arg(long, value_enum, requires = "queue")]
        priority: Option<queues::PriorityArg>,
        #[arg(long, value_parser = parse_sha256, help = "SHA-256 de referencia opcional: 64 caracteres hexadecimales; exige coincidencia antes de publicar")]
        sha256: Option<String>,
        #[command(flatten)]
        policy: PolicyArgs,
        #[arg(
            long,
            help = "Clave UUID reutilizable para reintentos de esta misma petición"
        )]
        idempotency_key: Option<Uuid>,
        #[arg(long, help = "Guardar sin iniciar; requiere liquid start UUID")]
        hold: bool,
        #[arg(
            long,
            help = "Esperar al resultado; una pausa sale con código 3 y Ctrl+C solo desconecta"
        )]
        wait: bool,
        #[arg(long, default_value_t = 3600, value_parser = clap::value_parser!(u64).range(1..=31_536_000), help = "Segundos para --wait, de 1 a 31536000")]
        timeout: u64,
    },
    /// Estado de control y trabajos residentes; usa jobs list para el catálogo completo.
    List,
    /// Mostrar estado, destino, huella local y error de un trabajo.
    Inspect { id: Uuid },
    /// Iniciar un trabajo guardado en cola; --revision protege la selección observada.
    Start {
        id: Uuid,
        #[arg(long)]
        revision: Option<u64>,
    },
    /// Detener un trabajo; no elimina archivos terminados.
    Cancel { id: Uuid },
    /// Pausar; Paused solo se confirma después de guardar las escrituras pendientes.
    Pause { id: Uuid },
    /// Reanudar un checkpoint candidato; el motor revalida archivo y servidor.
    Resume { id: Uuid },
    /// Reiniciar desde cero en otra generación, conservando el temporal anterior.
    Retry { id: Uuid },
    /// Cambiar el enlace y reiniciar desde cero; conserva temporal y referencia SHA-256.
    ReplaceSource { id: Uuid, url: String },
    /// Validar un enlace renovado y reanudar sólo si llega a la misma representación.
    RenewSource { id: Uuid, url: String },
    /// Editar la política de un trabajo detenido o en cola; conserva campos omitidos.
    Policy {
        id: Uuid,
        #[command(flatten)]
        changes: PolicyArgs,
    },
    /// Reemplazar hasta cuatro fuentes alternativas; sin URLs elimina la lista.
    Mirrors {
        id: Uuid,
        #[arg(num_args = 0..=4)]
        urls: Vec<String>,
    },
    /// Consultar o cambiar la lista compacta y el aviso al cerrar.
    Appearance(appearance::Args),
    /// Consultar o editar los límites compartidos por los clientes del perfil.
    Limits {
        #[command(subcommand)]
        action: Option<LimitsAction>,
    },
    /// Consultar o editar cuotas lógicas por pool; no son espacio físico libre.
    Storage {
        #[command(subcommand)]
        action: storage::Action,
    },
    /// Observar cambios durables en NDJSON; resincroniza si vence el cursor.
    Events {
        #[arg(long, default_value_t = 0)]
        after: u64,
        #[arg(long, value_parser = ["ndjson"], default_value = "ndjson")]
        format: String,
        #[arg(long, help = "Leer una vez y terminar")]
        once: bool,
    },
    /// Cerrar ordenadamente el daemon del perfil.
    DaemonStop,
    /// Abrir terminal: a Añadir, l Enlaces, b Colas, h Biblioteca, coma Ajustes, F7 Automatizaciones.
    Tui {
        #[arg(long, help = "Usar etiquetas y caracteres ASCII")]
        ascii: bool,
        #[arg(
            long,
            help = "Redibujar las secciones completas al navegar con un lector de pantalla"
        )]
        screen_reader: bool,
    },
}

fn main() -> ExitCode {
    if let Err(error) = liquid_i18n::initialize() {
        eprintln!("{error}");
        return ExitCode::from(1);
    }
    let raw: Vec<_> = std::env::args_os().collect();
    let language = help_language(&raw);
    let machine = raw
        .iter()
        .skip(1)
        .take_while(|word| *word != "--")
        .any(|word| word == "--json");
    let mut command = cli_command(language);
    if language != Language::En
        && (raw.len() == 1
            || raw
                .iter()
                .any(|word| word == "help" || word == "-h" || word == "--help"))
    {
        // Clap creates the help subcommand and its flags when the tree is built.
        command.build();
        command = help::headings(command, language);
    }
    let matches = command
        .try_get_matches_from_mut(raw)
        .unwrap_or_else(|error| argument_error::exit(error, language, machine));
    let args = Args::from_arg_matches(&matches)
        .unwrap_or_else(|error| argument_error::exit(error, language, machine));
    run_command(args, command)
}

fn cli_command(language: Language) -> clap::Command {
    let command = help::localize(Args::command(), language);
    let command = library::localize_help(
        queues::localize_help(
            downloads::localize_help(schedule::localize_help(command, language), language),
            language,
        ),
        language,
    );
    let command = tool_cli::localize_help(command, language);
    let command = browser::localize_help(command, language);
    let command = jobs::localize_help(command, language);
    let command = links::localize_help(command, language);
    completions::localize_help(profile_cli::localize_help(command, language), language)
        .bin_name("liquid")
}

fn run_command(args: Args, command: clap::Command) -> ExitCode {
    if let Action::Completions { shell } = args.command {
        return completions::run(command, shell, args.json, args.lang);
    }
    if let Action::Browser { action } = args.command {
        return ExitCode::from(browser::run(action, &args.profile, args.json, args.lang));
    }
    if let Action::Tui {
        ascii,
        screen_reader,
    } = args.command
    {
        if args.json {
            eprintln!("--json no se combina con tui / --json cannot be combined with tui");
            return ExitCode::from(2);
        }
        return match tui::run(args.profile, args.lang, args.no_color, ascii, screen_reader) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(1)
            }
        };
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => {
            eprintln!(
                "{}",
                if args.json {
                    "No se pudo iniciar el cliente / Cannot start client runtime".into()
                } else {
                    liquid_i18n::text(args.lang, "cli-input-runtime")
                }
            );
            return ExitCode::from(1);
        }
    };
    let observes = matches!(
        args.command,
        Action::Events { .. } | Action::Add { wait: true, .. }
    );
    let exit = runtime.block_on(execute(args));
    if observes {
        // After the command has returned, a cancelled read-only exchange may
        // still have a Windows pipe flush waiting on the peer in Tokio's
        // blocking pool. This short-lived CLI owns neither jobs nor disk writes.
        // Do not let that cleanup outlive the user's deadline indefinitely.
        runtime.shutdown_timeout(Duration::from_millis(100));
    }
    ExitCode::from(exit)
}

/// Read only the language needed to construct help. Clap still validates all
/// arguments, duplicates, command names and canonical enum values afterwards.
fn help_language(raw: &[std::ffi::OsString]) -> Language {
    let mut language = Language::Es;
    let mut values = raw.iter().skip(1);
    while let Some(value) = values.next() {
        if value == "--" {
            break;
        }
        let candidate = if value == "--lang" {
            values.next().and_then(|value| value.to_str())
        } else {
            value
                .to_str()
                .and_then(|value| value.strip_prefix("--lang="))
        };
        if let Some(value) = candidate
            && let Ok(parsed) = <Language as ValueEnum>::from_str(value, false)
        {
            language = parsed;
        }
    }
    language
}

async fn execute(args: Args) -> u8 {
    if let Action::Jobs {
        action:
            jobs::Action::Control {
                action,
                targets,
                apply,
            },
    } = args.command
    {
        return jobs::control(args.profile, action, targets, apply, args.json, args.lang).await;
    }
    let client = match Client::new(args.profile) {
        Ok(client) => client,
        Err(error) => return report_transport(&error, args.json),
    };
    if !matches!(args.command, Action::DaemonStop)
        && !matches!(&args.command, Action::Tools(i) if i.offline())
        && let Err(error) = client.ensure_daemon().await
    {
        return report_transport(&error, args.json);
    }
    match args.command {
        Action::Tools(input) => tool_cli::execute(&client, input, args.json, args.lang).await,
        Action::Schedule { action } => {
            schedule::execute(&client, action, args.json, args.lang).await
        }
        Action::ProfileControl { action } => {
            profile_cli::execute(&client, action, args.json, args.lang).await
        }
        Action::Jobs { action } => jobs::execute(&client, action, args.json, args.lang).await,
        Action::Library { action } => library::execute(&client, action, args.json, args.lang).await,
        Action::Profiles { action } => {
            configuration::profiles(&client, action, args.json, args.lang).await
        }
        Action::TransferDefaults { action } => {
            configuration::defaults(&client, action, args.json, args.lang).await
        }
        Action::Options { action } => {
            configuration::job_options(&client, action, args.json, args.lang).await
        }
        Action::Queues { action } => queues::execute(&client, action, args.json, args.lang).await,
        Action::Links { action } => links::execute(&client, action, args.json, args.lang).await,
        Action::Events { after, once, .. } => watch_events(&client, after, once).await,
        Action::Mirrors { id, urls } => {
            let revision = match client.call(Command::Inspect { id }).await {
                Ok(Reply::Job(job)) => job.revision,
                error @ (Err(_) | Ok(Reply::Error(_))) => {
                    return print_result(error, args.json, args.lang);
                }
                _ => return report_transport("Unexpected daemon job response", args.json),
            };
            print_result(
                client
                    .call(Command::SetMirrors {
                        id,
                        urls,
                        expected_revision: Some(revision),
                    })
                    .await,
                args.json,
                args.lang,
            )
        }
        Action::Policy { id, changes } => {
            if changes.inherit_mode || changes.inherit_streams || changes.inherit_rate {
                return queues::queue_input_error(
                    args.json,
                    args.lang,
                    "options_preview_required",
                    "cli-input-preview-inherit",
                    "Use options apply/reset to inherit fields with a preview",
                );
            }
            let job = match client.call(Command::Inspect { id }).await {
                Ok(Reply::Job(job)) => job,
                error @ (Err(_) | Ok(Reply::Error(_))) => {
                    return print_result(error, args.json, args.lang);
                }
                _ => return report_transport("Unexpected daemon job response", args.json),
            };
            let policy = changes.apply(job.policy);
            if let Err(problem) = policy.validate() {
                return print_result(Ok(Reply::Error(problem)), args.json, args.lang);
            }
            print_result(
                client
                    .call(Command::SetPolicy {
                        id,
                        policy,
                        expected_revision: Some(job.revision),
                    })
                    .await,
                args.json,
                args.lang,
            )
        }
        Action::Storage { action } => storage::execute(&client, action, args.json, args.lang).await,
        Action::Appearance(input) => {
            appearance::execute(&client, input, args.json, args.lang).await
        }
        Action::Limits { action } => {
            let snapshot = match client.call(Command::List).await {
                Ok(Reply::Snapshot(snapshot)) => snapshot,
                error @ (Err(_) | Ok(Reply::Error(_))) => {
                    return print_resource_result(error, args.json, args.lang);
                }
                _ => return report_transport("Unexpected daemon snapshot response", args.json),
            };
            if let Some(LimitsAction::Set { changes }) = action {
                let limits = changes.apply(snapshot.limits);
                if let Err(problem) = limits.validate() {
                    return print_resource_result(Ok(Reply::Error(problem)), args.json, args.lang);
                }
                print_resource_result(
                    client
                        .call(Command::SetLimits {
                            limits,
                            expected_revision: snapshot.limits_revision,
                        })
                        .await,
                    args.json,
                    args.lang,
                )
            } else {
                print_resource_result(
                    Ok(Reply::Limits {
                        limits: snapshot.limits,
                        revision: snapshot.limits_revision,
                    }),
                    args.json,
                    args.lang,
                )
            }
        }
        Action::Add {
            url,
            output,
            queue,
            queue_revision,
            inherit_name,
            priority,
            sha256,
            policy,
            idempotency_key,
            hold,
            wait,
            timeout,
        } => {
            let start_mode = if hold {
                StartMode::Held
            } else {
                StartMode::Immediate
            };
            let key = idempotency_key.unwrap_or_else(Uuid::new_v4);
            let destination = match output.map(absolute_output).transpose() {
                Ok(path) => path,
                Err(_) => {
                    return queues::queue_input_error(
                        args.json,
                        args.lang,
                        "invalid_destination",
                        "configuration-cli-invalid-destination",
                        "Invalid destination",
                    );
                }
            };
            let command = if let Some(queue_id) = queue {
                let fields = policy.fields();
                let selection = match queues::resolve_selection(
                    &client,
                    queue_id,
                    queue_revision,
                    args.json,
                    args.lang,
                )
                .await
                {
                    Ok(value) => value,
                    Err(exit) => return exit,
                };
                let destination = match (destination, inherit_name) {
                    (Some(path), None) => {
                        liquid_protocol::queues::QueueDestination::Explicit { path }
                    }
                    (None, Some(name)) => {
                        liquid_protocol::queues::QueueDestination::Inherited { name }
                    }
                    _ => {
                        return queues::queue_input_error(
                            args.json,
                            args.lang,
                            "invalid_destination",
                            "cli-input-choose-destination",
                            "Choose explicit destination or inherited name",
                        );
                    }
                };
                Command::AddToQueue {
                    start_mode,
                    url,
                    idempotency_key: key,
                    expected_sha256: sha256,
                    options: liquid_protocol::queues::QueueAddOptions {
                        fields: Some(fields),
                        configuration_stamp: None,
                        selection,
                        priority: priority.unwrap_or_default().into(),
                        destination,
                        policy_override: None,
                    },
                }
            } else {
                if policy.inherit_mode || policy.inherit_streams || policy.inherit_rate {
                    return queues::queue_input_error(
                        args.json,
                        args.lang,
                        "queue_required",
                        "cli-input-queue-required",
                        "Provide --queue to inherit fields",
                    );
                }
                let Some(destination) = destination else {
                    return queues::queue_input_error(
                        args.json,
                        args.lang,
                        "invalid_destination",
                        "cli-input-output-required",
                        "Provide --output",
                    );
                };
                Command::Add {
                    start_mode,
                    url,
                    destination,
                    idempotency_key: key,
                    expected_sha256: sha256,
                    policy: policy.apply(TransferPolicy::default()),
                }
            };
            match configuration::configured_call(&client, command, idempotency_key.is_some()).await
            {
                Ok(Reply::RetiredRecord(receipt)) => {
                    print_result(Ok(Reply::RetiredRecord(receipt)), args.json, args.lang)
                }
                Ok(Reply::Job(job)) if wait => {
                    if !args.json {
                        eprintln!(
                            "{}: {}",
                            liquid_i18n::job_state(downloads::locale(args.lang), &job.state),
                            job.id
                        );
                    }
                    wait_for_job(&client, job, timeout, args.json, args.lang).await
                }
                Ok(reply) if wait && !matches!(reply, Reply::Error(_)) => {
                    report_transport("Unexpected daemon response to add --wait", args.json)
                }
                result => print_result(result, args.json, args.lang),
            }
        }
        action => {
            let command = match action {
                Action::List => Command::List,
                Action::Inspect { id } => Command::Inspect { id },
                Action::Start { id, revision } => Command::Start {
                    id,
                    expected_revision: revision,
                },
                Action::Cancel { id } => Command::Cancel {
                    id,
                    expected_revision: None,
                },
                Action::Pause { id } => Command::Pause {
                    id,
                    expected_revision: None,
                },
                Action::Resume { id } => Command::Resume {
                    id,
                    expected_revision: None,
                },
                Action::Retry { id } => Command::Retry {
                    id,
                    expected_revision: None,
                },
                Action::ReplaceSource { id, url } => Command::ReplaceSource {
                    id,
                    new_url: url,
                    expected_revision: None,
                },
                Action::RenewSource { id, url } => Command::RenewSource {
                    id,
                    new_url: url,
                    expected_revision: None,
                },
                Action::DaemonStop => Command::Shutdown,
                _ => unreachable!("handled above"),
            };
            print_result(client.call(command).await, args.json, args.lang)
        }
    }
}

#[derive(Debug)]
enum OutputPathError {
    Empty,
    CurrentDirectory,
}
impl OutputPathError {
    fn key(&self) -> &'static str {
        match self {
            Self::Empty => "cli-input-destination-file",
            Self::CurrentDirectory => "cli-input-current-directory",
        }
    }
}
impl std::fmt::Display for OutputPathError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Preserve existing machine-mode diagnostics written to stderr.
        formatter.write_str(match self {
            Self::Empty => "Indica el archivo de destino / Provide a destination file",
            Self::CurrentDirectory => {
                "No se puede resolver la carpeta actual / Cannot resolve current directory"
            }
        })
    }
}
fn absolute_output(path: PathBuf) -> Result<PathBuf, OutputPathError> {
    if path.as_os_str().is_empty() {
        return Err(OutputPathError::Empty);
    }
    if path.is_absolute() {
        return Ok(path);
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .map_err(|_| OutputPathError::CurrentDirectory)
}

fn parse_sha256(value: &str) -> Result<String, String> {
    normalize_sha256(value).map_err(|problem| problem.to_string())
}

fn mode_text(mode: TransferMode, language: Language) -> String {
    liquid_i18n::transfer_mode(crate::downloads::locale(language), mode)
}
fn rate_text(rate: Option<u64>, language: Language) -> String {
    liquid_i18n::bandwidth_cap(crate::downloads::locale(language), rate)
}

fn emit_json(value: &serde_json::Value) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, value)?;
    writeln!(stdout)?;
    stdout.flush()
}

fn report_transport(message: &str, json: bool) -> u8 {
    if json {
        let _ = emit_json(
            &serde_json::json!({"schema_version": PROTOCOL_VERSION, "error": {"code": "daemon_unavailable", "message": message}}),
        );
    } else {
        eprintln!("{message}");
    }
    4
}

fn print_resource_result(result: Result<Reply, String>, json: bool, language: Language) -> u8 {
    if !json && let Ok(Reply::Error(problem)) = &result {
        eprintln!(
            "{}",
            liquid_i18n::resource_problem(downloads::locale(language), problem)
        );
        return 1;
    }
    print_result(result, json, language)
}

fn print_result(result: Result<Reply, String>, json: bool, language: Language) -> u8 {
    let reply = match result {
        Ok(reply) => reply,
        Err(error) => return report_transport(&error, json),
    };
    if matches!(
        reply,
        Reply::Provider(_)
            | Reply::Discovery(_)
            | Reply::Media(_)
            | Reply::Workflow(_)
            | Reply::Automation(_)
            | Reply::Torrent(_)
            | Reply::FileTransfer(_)
            | Reply::Upload(_)
            | Reply::Sharing(_)
    ) {
        return tool_cli::print_tool_reply(&reply, json, language);
    }
    let exit = if matches!(&reply, Reply::Schedule(state) if schedule::intervention(state)) {
        3
    } else if matches!(reply, Reply::Error(_))
        || matches!(&reply,Reply::Selection(report) if report.rows.iter().any(|row|row.result.is_err()))
    {
        1
    } else {
        0
    };
    if json {
        if emit_json(&serde_json::json!({"schema_version": PROTOCOL_VERSION, "reply": reply}))
            .is_err()
        {
            return 1;
        }
        return exit;
    }
    match reply {
        Reply::Provider(_)
        | Reply::Discovery(_)
        | Reply::Media(_)
        | Reply::Workflow(_)
        | Reply::Automation(_)
        | Reply::Torrent(_)
        | Reply::FileTransfer(_)
        | Reply::Upload(_)
        | Reply::Sharing(_) => unreachable!("handled above"),
        Reply::BrowserCapture(status) => println!("{}", status.identity.capture_id),
        Reply::Selection(report) => jobs::print_report(&report, language),
        Reply::Schedule(state) => {
            for line in schedule::state_lines(&state, language) {
                println!("{line}");
            }
        }
        Reply::SchedulePreview(preview) => {
            for line in schedule::preview_lines(&preview, language) {
                println!("{line}");
            }
        }
        Reply::ProfileControl(control) => {
            for line in profile_control_tui::summary(&control, language) {
                println!("{line}");
            }
        }
        Reply::Library(page) => library::print_page(&page, language),
        Reply::RetiredRecord(receipt) => library::print_receipt(&receipt, language),
        Reply::ArtifactTarget(target) => library::print_target(&target, language),
        Reply::FileAction(result) => {
            for line in
                liquid_i18n::file_action_result_lines(crate::downloads::locale(language), &result)
            {
                println!("{line}");
            }
        }
        Reply::TransferProfile(profile) => println!(
            "{} r{} {}",
            profile.id,
            profile.revision,
            safe_text(&profile.config.name)
        ),
        Reply::TransferProfileRemoved { id } => println!(
            "{}",
            liquid_i18n::format(
                crate::downloads::locale(language),
                "forms-cli-profile-removed",
                &[("id", liquid_i18n::Arg::Text(&id.to_string()))]
            )
        ),
        Reply::TransferDefaults(defaults) => println!(
            "r{}: {} / {} / {}; {}",
            defaults.revision,
            mode_text(defaults.policy.mode, language),
            defaults.policy.max_streams,
            rate_text(defaults.policy.bytes_per_second, language),
            defaults
                .directory
                .as_ref()
                .map(|p| safe_text(&p.to_string_lossy()))
                .unwrap_or_else(|| liquid_i18n::text(
                    crate::downloads::locale(language),
                    "forms-common-no-directory"
                ))
        ),
        Reply::Options(preview) => {
            configuration::print_resolved(&preview.resolved, language);
            if let Some(path) = preview.destination {
                println!(
                    "{}",
                    liquid_i18n::format(
                        crate::downloads::locale(language),
                        "forms-cli-destination",
                        &[(
                            "value",
                            liquid_i18n::Arg::Message(&liquid_i18n::display_value(
                                &path.to_string_lossy()
                            ))
                        )]
                    )
                );
            }
        }
        Reply::Queue(queue) => queues::print_queue(&queue, language),
        Reply::QueueRemoved { id } => println!(
            "{}",
            liquid_i18n::format(
                downloads::locale(language),
                "queues-cli-removed",
                &[("id", liquid_i18n::Arg::Text(&id.to_string()))]
            )
        ),
        Reply::Snapshot(snapshot) => {
            if snapshot.schedule.enabled
                && snapshot.schedule.last_result == liquid_protocol::ScheduleResult::NeedsReview
            {
                println!(
                    "{}",
                    downloads::tr(language, "downloads-cli-schedule-review")
                );
            }
            for line in profile_control_tui::summary(&snapshot.profile_control, language) {
                println!("{line}");
            }
            for line in storage_usage::details(
                &snapshot.storage,
                storage_usage::Availability::Current,
                language,
            ) {
                println!("{line}");
            }
            for line in storage_usage::metadata_details(Some(&snapshot.metadata_limits), language) {
                println!("{line}");
            }
            for line in storage_usage::budget_details(
                Some((&snapshot.storage, &snapshot.storage_budget)),
                language,
            ) {
                println!("{line}");
            }
            println!(
                "{}",
                liquid_i18n::format(
                    downloads::locale(language),
                    "downloads-cli-control-view",
                    &[
                        (
                            "resident",
                            liquid_i18n::Arg::Text(&snapshot.catalog.resident.to_string())
                        ),
                        (
                            "total",
                            liquid_i18n::Arg::Text(&snapshot.catalog.total.to_string())
                        ),
                        (
                            "active",
                            liquid_i18n::Arg::Text(&snapshot.catalog.active.to_string())
                        ),
                    ]
                )
            );
            println!("{}", downloads::tr(language, "downloads-cli-resident-only"));
            if snapshot.background.running().next().is_some() {
                println!("{}", downloads::tr(language, "activity-title"));
                for (group, count) in snapshot.background.running() {
                    println!(
                        "{}",
                        liquid_i18n::running_tool_label(language, group, count)
                    );
                }
            } else if snapshot.catalog.total == 0 {
                println!("{}", downloads::tr(language, "downloads-cli-empty"));
            }
            for job in snapshot.jobs {
                print_job(&job, language, false);
            }
        }
        Reply::Job(job) => print_job(&job, language, true),
        Reply::Jobs(page) => jobs::print_page(&page, language),
        Reply::Batch(batch) => links::print_batch(&batch, language),
        Reply::Packages(detail) => {
            for line in liquid_i18n::package_detail_lines(downloads::locale(language), &detail) {
                println!("{line}");
            }
        }
        Reply::BatchOrigin(detail) => println!(
            "{}",
            liquid_i18n::package_origin(downloads::locale(language), &detail)
        ),
        Reply::BatchRemoved { id } => println!(
            "{}",
            liquid_i18n::format(
                downloads::locale(language),
                "links-cli-removed",
                &[("id", liquid_i18n::Arg::Text(&id.to_string()))]
            )
        ),
        Reply::StorageQuotas { quotas, revision } => {
            for line in liquid_i18n::quota_lines(downloads::locale(language), &quotas, revision) {
                println!("{line}");
            }
        }
        Reply::Appearance { appearance, .. } => appearance::print(appearance, language),
        Reply::Limits { limits, revision } => {
            for line in liquid_i18n::limits_lines(downloads::locale(language), &limits, revision) {
                println!("{line}");
            }
        }
        Reply::Accepted => println!("{}", downloads::tr(language, "downloads-cli-accepted")),
        Reply::Error(problem) => eprintln!(
            "{}",
            liquid_i18n::problem(downloads::locale(language), &problem)
        ),
        Reply::Events { .. } => return report_transport("Unexpected daemon response", false),
    }
    exit
}

fn print_job(job: &Job, language: Language, detail: bool) {
    for line in downloads::job_lines(job, language, detail) {
        println!("{line}");
    }
}

pub fn safe_text(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

fn wait_exit(state: &JobState) -> Option<u8> {
    match state {
        JobState::Completed => Some(0),
        JobState::Held | JobState::Paused => Some(3),
        JobState::Failed | JobState::Cancelled | JobState::Interrupted => Some(1),
        _ => None,
    }
}

async fn wait_for_job(
    client: &Client,
    job: Job,
    seconds: u64,
    json: bool,
    language: Language,
) -> u8 {
    let id = job.id;
    // Only observe an already accepted job. Dropping the read future cannot
    // cancel or repeat the Add. Cover IPC reads as well as the polling delay.
    tokio::select! {
        biased;
        signal = disconnect_signal() => {
            if signal.is_err() { return signal_unavailable(json, language); }
            if json && emit_json(&serde_json::json!({"schema_version":PROTOCOL_VERSION,"kind":"wait_detached","job_id":id})).is_err() {
                return 1;
            }
            eprintln!("{}", downloads::tr(language,"downloads-cli-wait-detached"));
            0
        }
        _ = tokio::time::sleep(Duration::from_secs(seconds)) => {
            if json {
                if emit_json(&serde_json::json!({"schema_version":PROTOCOL_VERSION,"error":{"code":"wait_timeout","job_id":id}})).is_err() { return 1; }
            } else {
                eprintln!("{}", downloads::tr(language,"downloads-cli-wait-timeout"));
            }
            5
        }
        result = poll_job(client, job, json, language) => result,
    }
}

fn signal_unavailable(json: bool, language: Language) -> u8 {
    if json {
        let _ = emit_json(
            &serde_json::json!({"schema_version":PROTOCOL_VERSION,"error":{"code":"signal_unavailable"}}),
        );
    } else {
        eprintln!(
            "{}",
            downloads::tr(language, "downloads-cli-signal-unavailable")
        );
    }
    1
}

async fn poll_job(client: &Client, mut job: Job, json: bool, language: Language) -> u8 {
    loop {
        if let Some(exit) = wait_exit(&job.state) {
            let printed = print_result(Ok(Reply::Job(job)), json, language);
            return if printed != 0 { printed } else { exit };
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
        match client.call(Command::Inspect { id: job.id }).await {
            Ok(Reply::RetiredRecord(receipt)) => {
                return print_result(Ok(Reply::RetiredRecord(receipt)), json, language);
            }
            Ok(Reply::Job(updated)) => job = updated,
            Ok(Reply::Error(problem)) => {
                return print_result(Ok(Reply::Error(problem)), json, language);
            }
            Err(error) => return report_transport(&error, json),
            Ok(_) => return report_transport("Unexpected daemon response while waiting", json),
        }
    }
}

async fn watch_events(client: &Client, cursor: u64, once: bool) -> u8 {
    tokio::select! {
        biased;
        signal = disconnect_signal() => if signal.is_ok() { 0 } else { signal_unavailable(true, Language::En) },
        result = read_events(client, cursor, once) => result,
    }
}

async fn disconnect_signal() -> io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut interrupt = signal(SignalKind::interrupt())?;
        let mut terminate = signal(SignalKind::terminate())?;
        let mut hangup = signal(SignalKind::hangup())?;
        let received = tokio::select! {
            received = interrupt.recv() => received,
            received = terminate.recv() => received,
            received = hangup.recv() => received,
        };
        received.ok_or_else(|| io::Error::other("signal listener closed"))
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}

async fn read_events(client: &Client, mut cursor: u64, once: bool) -> u8 {
    loop {
        match client.call(Command::Observe { after: cursor }).await {
            Ok(Reply::Events {
                cursor: next,
                reset_required,
                events,
            }) => {
                if reset_required {
                    match client.call(Command::List).await {
                        Ok(Reply::Snapshot(snapshot)) => {
                            cursor = snapshot.cursor;
                            if emit_json(&serde_json::json!({"schema_version":PROTOCOL_VERSION,"kind":"snapshot","scope":"hot_control","catalog_requires_query":true,"data":snapshot})).is_err() { return 1; }
                        }
                        Ok(Reply::Error(problem)) => {
                            return print_result(Ok(Reply::Error(problem)), true, Language::En);
                        }
                        Err(error) => return report_transport(&error, true),
                        Ok(_) => {
                            return report_transport("Unexpected daemon snapshot response", true);
                        }
                    }
                } else {
                    for event in events {
                        if emit_json(&serde_json::json!({"schema_version":PROTOCOL_VERSION,"kind":"event","data":event})).is_err() { return 1; }
                    }
                    cursor = next;
                }
            }
            Ok(Reply::Error(problem)) => {
                return print_result(Ok(Reply::Error(problem)), true, Language::En);
            }
            Err(error) => return report_transport(&error, true),
            Ok(_) => return report_transport("Unexpected daemon events response", true),
        }
        if once {
            return 0;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_language_reads_global_forms_without_consuming_clap_validation() {
        for (arguments, expected) in [
            (vec!["liquid", "schedule", "--help"], Language::Es),
            (
                vec!["liquid", "--lang", "en", "schedule", "--help"],
                Language::En,
            ),
            (
                vec!["liquid", "schedule", "--lang=en", "--help"],
                Language::En,
            ),
            (vec!["liquid", "--lang", "xx", "schedule"], Language::Es),
            (vec!["liquid", "schedule", "--", "--lang=en"], Language::Es),
        ] {
            let raw: Vec<_> = arguments
                .into_iter()
                .map(std::ffi::OsString::from)
                .collect();
            assert_eq!(help_language(&raw), expected);
        }
        // The lightweight selection does not authorize duplicate options.
        assert!(
            Args::try_parse_from(["liquid", "--lang", "en", "--lang", "es", "schedule", "get"])
                .is_err()
        );
    }

    #[test]
    fn profile_control_cli_keeps_replay_nonce_bound_to_its_observed_revision() {
        let request_id = Uuid::new_v4().to_string();
        assert!(Args::try_parse_from(["liquid", "profile-control", "show", "--json"]).is_ok());
        for action in ["pause", "continue"] {
            assert!(Args::try_parse_from(["liquid", "profile-control", action]).is_ok());
            assert!(
                Args::try_parse_from([
                    "liquid",
                    "profile-control",
                    action,
                    "--request-id",
                    &request_id
                ])
                .is_err()
            );
            let parsed = Args::try_parse_from([
                "liquid",
                "profile-control",
                action,
                "--request-id",
                &request_id,
                "--revision",
                "7",
                "--json",
                "--profile",
                "isolated",
            ])
            .unwrap();
            assert!(parsed.json);
            assert_eq!(parsed.profile, "isolated");
            match parsed.command {
                Action::ProfileControl {
                    action:
                        ProfileControlAction::Pause {
                            request_id: Some(id),
                            revision: Some(7),
                        },
                }
                | Action::ProfileControl {
                    action:
                        ProfileControlAction::Continue {
                            request_id: Some(id),
                            revision: Some(7),
                        },
                } => assert_eq!(id.to_string(), request_id),
                _ => panic!("Exact profile-control replay arguments must be retained"),
            }
        }
        assert!(
            Args::try_parse_from(["liquid", "profile-control", "pause", "--revision", "-1"])
                .is_err()
        );
    }

    #[test]
    fn queue_cli_distinguishes_inherited_destination_and_policy_from_legacy_add() {
        let id = Uuid::new_v4().to_string();
        assert!(
            Args::try_parse_from([
                "liquid",
                "add",
                "https://example.test/a",
                "--output",
                "a.bin"
            ])
            .is_ok()
        );
        let inherited = Args::try_parse_from([
            "liquid",
            "add",
            "https://example.test/a",
            "--queue",
            &id,
            "--inherit-name",
            "a.bin",
            "--hold",
        ])
        .unwrap();
        assert!(matches!(
            inherited.command,
            Action::Add {
                output: None,
                queue: Some(_),
                inherit_name: Some(_),
                ..
            }
        ));
        assert!(
            Args::try_parse_from([
                "liquid",
                "add",
                "https://example.test/a",
                "--queue",
                &id,
                "--inherit-name",
                "a.bin",
                "--output",
                "other.bin"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "add",
                "https://example.test/a",
                "--inherit-name",
                "a.bin"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "add",
                "https://example.test/a",
                "--output",
                "a.bin",
                "--priority",
                "high"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "queues",
                "edit",
                &id,
                "--revision",
                "2",
                "--inherit-policy",
                "--mode",
                "manual"
            ])
            .is_err()
        );
        assert!(Args::try_parse_from(["liquid", "queues", "remove", &id]).is_err());
        assert!(
            Args::try_parse_from([
                "liquid",
                "queues",
                "assign",
                &id,
                "--queue",
                &id,
                "--revision",
                "3",
                "--queue-revision",
                "7"
            ])
            .is_ok()
        );
    }

    #[test]
    fn queue_add_fields_are_stable_and_distinguish_inherit_from_unlimited() {
        use liquid_protocol::options::Override;
        let none = PolicyArgs::default();
        assert!(none.fields().is_empty());
        let partial = PolicyArgs {
            mode: Some(ModeArg::Manual),
            ..Default::default()
        };
        assert_eq!(partial.fields().mode, Override::Set(TransferMode::Manual));
        assert_eq!(partial.fields().max_streams, Override::Inherit);
        assert_eq!(partial.patch().max_streams, None);
        let unlimited = PolicyArgs {
            rate: Some(0),
            ..Default::default()
        };
        assert_eq!(unlimited.fields().bytes_per_second, Override::Set(None));
        let reset = PolicyArgs {
            inherit_rate: true,
            ..Default::default()
        };
        assert_eq!(reset.patch().bytes_per_second, Some(Override::Inherit));
        assert_eq!(
            partial.apply(TransferPolicy::default()).mode,
            TransferMode::Manual
        );
    }
    #[test]
    fn transfer_recipe_cli_has_revision_guarded_crud_defaults_and_selective_reset() {
        let id = Uuid::new_v4().to_string();
        for args in [
            vec![
                "liquid", "profiles", "create", "Video", "--mode", "manual", "--rate", "0",
            ],
            vec![
                "liquid",
                "profiles",
                "edit",
                &id,
                "--revision",
                "3",
                "--inherit-streams",
                "--no-directory",
            ],
            vec!["liquid", "profiles", "remove", &id, "--revision", "3"],
            vec!["liquid", "transfer-defaults", "get"],
            vec![
                "liquid",
                "transfer-defaults",
                "set",
                "--revision",
                "4",
                "--rate",
                "0",
            ],
            vec![
                "liquid",
                "options",
                "preview",
                &id,
                "--revision",
                "2",
                "--inherit-rate",
            ],
            vec![
                "liquid",
                "options",
                "reset",
                &id,
                "--revision",
                "2",
                "--rate",
            ],
            vec![
                "liquid",
                "options",
                "apply",
                &id,
                "--revision",
                "2",
                "--max-streams",
                "3",
                "--rate",
                "0",
            ],
        ] {
            assert!(Args::try_parse_from(args.clone()).is_ok(), "{args:?}");
        }
        for args in [
            vec!["liquid", "profiles", "remove", &id],
            vec!["liquid", "options", "reset", &id],
            vec![
                "liquid",
                "profiles",
                "create",
                "A",
                "--rate",
                "0",
                "--inherit-rate",
            ],
            vec![
                "liquid",
                "profiles",
                "create",
                "A",
                "--directory",
                "here",
                "--no-directory",
            ],
        ] {
            assert!(Args::try_parse_from(args.clone()).is_err(), "{args:?}");
        }
        let parsed = Args::try_parse_from([
            "liquid",
            "add",
            "https://example.test/a",
            "--queue",
            &id,
            "--inherit-name",
            "a.bin",
            "--max-streams",
            "2",
        ])
        .unwrap();
        let Action::Add { policy, .. } = parsed.command else {
            panic!("add")
        };
        assert_eq!(
            policy.fields().max_streams,
            liquid_protocol::options::Override::Set(2)
        );
        assert_eq!(
            policy.fields().mode,
            liquid_protocol::options::Override::Inherit
        );
    }
    #[test]
    fn batch_queue_cli_requires_clear_directory_scope_and_revision() {
        let id = Uuid::new_v4().to_string();
        assert!(
            Args::try_parse_from([
                "liquid",
                "links",
                "create",
                "input.txt",
                "--queue",
                &id,
                "--inherit-directory"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "links",
                "create",
                "input.txt",
                "--inherit-directory"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "links",
                "create",
                "input.txt",
                "--queue",
                &id,
                "--inherit-directory",
                "--directory",
                "elsewhere"
            ])
            .is_err()
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "links",
                "queue",
                &id,
                "--revision",
                "2",
                "--queue",
                &id,
                "--queue-revision",
                "3",
                "--inherit-directory"
            ])
            .is_ok()
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "links",
                "queue",
                &id,
                "--revision",
                "2",
                "--queue",
                &id
            ])
            .is_err()
        );
    }
    #[test]
    fn json_flag_works_after_subcommand() {
        let parsed =
            Args::try_parse_from(["liquid", "list", "--json", "--profile", "test"]).unwrap();
        assert!(parsed.json);
        assert_eq!(parsed.profile, "test");
    }
    #[test]
    fn links_create_accepts_one_to_eight_file_inputs_and_keeps_stdin_compatible() {
        for inputs in [
            vec!["one.txt"],
            vec!["-"],
            vec!["one.txt", "two.txt"],
            vec!["1", "2", "3", "4", "5", "6", "7", "8"],
        ] {
            let mut arguments = vec!["liquid", "links", "create"];
            arguments.extend(inputs.iter().copied());
            arguments.extend(["--directory", "downloads", "--json"]);
            let parsed = Args::try_parse_from(arguments).unwrap();
            assert!(parsed.json);
            assert!(
                matches!(parsed.command, Action::Links { action: links::Action::Create { inputs: paths, .. } } if paths == inputs.iter().map(|input| PathBuf::from(*input)).collect::<Vec<_>>())
            );
        }
        assert!(
            Args::try_parse_from(["liquid", "links", "create", "--directory", "downloads"])
                .is_err()
        );
        let parsed = Args::try_parse_from([
            "liquid",
            "links",
            "create",
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "7",
            "8",
            "9",
            "--directory",
            "downloads",
            "--json",
        ])
        .unwrap();
        assert!(
            matches!(parsed.command, Action::Links { action: links::Action::Create { inputs, .. } } if inputs.len() == 9),
            "excess file selections reach the private JSON validation before any file I/O"
        );
    }
    #[test]
    fn batch_cli_requires_revision_and_an_explicit_submit_mode() {
        let id = Uuid::new_v4().to_string();
        assert!(
            Args::try_parse_from(["liquid", "links", "submit", &id, "--revision", "7"]).is_err()
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "links",
                "submit",
                &id,
                "--revision",
                "7",
                "--hold",
                "--start"
            ])
            .is_err()
        );
        assert!(Args::try_parse_from(["liquid", "links", "submit", &id, "--start"]).is_err());
        let parsed = Args::try_parse_from([
            "liquid",
            "links",
            "submit",
            &id,
            "--revision",
            "7",
            "--hold",
            "--json",
        ])
        .unwrap();
        assert!(parsed.json);
        assert!(matches!(
            parsed.command,
            Action::Links {
                action: links::Action::Submit {
                    hold: true,
                    revision: 7,
                    ..
                }
            }
        ));
        let parsed = Args::try_parse_from([
            "liquid",
            "links",
            "select",
            &id,
            "--revision",
            "7",
            "--value",
            "yes",
            "--rows",
            "1,2",
        ])
        .unwrap();
        assert!(
            matches!(parsed.command,Action::Links{action:links::Action::Select{rows,..}} if rows==vec![1,2])
        );
        assert!(
            Args::try_parse_from([
                "liquid",
                "links",
                "select",
                &id,
                "--revision",
                "7",
                "--value",
                "yes"
            ])
            .is_err()
        );
    }
    #[test]
    fn output_uses_client_working_directory() {
        let resolved = absolute_output(PathBuf::from("artifact.bin")).unwrap();
        assert_eq!(
            resolved,
            std::env::current_dir().unwrap().join("artifact.bin")
        );
    }
    #[test]
    fn filenames_cannot_inject_terminal_controls() {
        assert_eq!(safe_text("bad\u{1b}[2J\nname"), "bad [2J name");
    }
    #[test]
    fn paused_wait_requires_intervention_but_pausing_keeps_waiting() {
        assert_eq!(wait_exit(&JobState::Held), Some(3));
        assert_eq!(wait_exit(&JobState::Pausing), None);
        assert_eq!(wait_exit(&JobState::Paused), Some(3));
        assert_eq!(wait_exit(&JobState::Completed), Some(0));
        assert_eq!(wait_exit(&JobState::Failed), Some(1));
    }
    #[test]
    fn held_add_and_start_are_explicit_cli_intentions() {
        let parsed = Args::try_parse_from([
            "liquid",
            "add",
            "https://example.test/file",
            "--output",
            "held.bin",
            "--hold",
            "--wait",
            "--json",
        ])
        .unwrap();
        assert!(parsed.json);
        assert!(matches!(
            parsed.command,
            Action::Add {
                hold: true,
                wait: true,
                ..
            }
        ));
        let parsed = Args::try_parse_from([
            "liquid",
            "add",
            "https://example.test/file",
            "--output",
            "now.bin",
        ])
        .unwrap();
        assert!(matches!(parsed.command, Action::Add { hold: false, .. }));
        let id = Uuid::new_v4();
        let parsed = Args::try_parse_from([
            "liquid",
            "start",
            &id.to_string(),
            "--revision",
            "8",
            "--json",
        ])
        .unwrap();
        assert!(
            matches!(parsed.command, Action::Start { id: actual, revision: Some(8) } if actual == id)
        );
    }
    #[test]
    fn recovery_commands_accept_uuid_and_json() {
        let id = Uuid::new_v4().to_string();
        for verb in ["pause", "resume", "retry"] {
            let parsed = Args::try_parse_from(["liquid", verb, &id, "--json"]).unwrap();
            assert!(parsed.json);
            match parsed.command {
                Action::Pause { id: actual }
                | Action::Resume { id: actual }
                | Action::Retry { id: actual } => assert_eq!(actual.to_string(), id),
                _ => panic!("wrong recovery command"),
            }
        }
    }
    #[test]
    fn reference_option_normalizes_before_connecting_and_rejects_invalid_hashes() {
        let hash = "AB".repeat(32);
        let parsed = Args::try_parse_from([
            "liquid",
            "add",
            "https://example.test/file",
            "--output",
            "file.bin",
            "--sha256",
            &format!(" {hash} "),
        ])
        .unwrap();
        let Action::Add { sha256, .. } = parsed.command else {
            panic!("expected Add");
        };
        assert_eq!(sha256, Some(hash.to_ascii_lowercase()));
        for invalid in [
            "abcd".to_owned(),
            "g".repeat(64),
            "０".repeat(64),
            "".into(),
        ] {
            assert!(
                Args::try_parse_from([
                    "liquid",
                    "add",
                    "https://example.test/file",
                    "--output",
                    "file.bin",
                    "--sha256",
                    &invalid
                ])
                .is_err()
            );
        }
    }
    #[test]
    fn policy_flags_preserve_omitted_values_and_explicit_zero_clears_rate() {
        let id = Uuid::new_v4().to_string();
        let parsed =
            Args::try_parse_from(["liquid", "policy", &id, "--mode", "manual", "--rate", "0"])
                .unwrap();
        let Action::Policy { changes, .. } = parsed.command else {
            panic!("policy")
        };
        let edited = changes.apply(TransferPolicy {
            mode: TransferMode::Auto,
            max_streams: 12,
            bytes_per_second: Some(8192),
        });
        assert_eq!(edited.mode, TransferMode::Manual);
        assert_eq!(edited.max_streams, 12);
        assert_eq!(edited.bytes_per_second, None);
        assert!(Args::try_parse_from(["liquid", "policy", &id, "--max-streams", "65"]).is_err());
        let parsed = Args::try_parse_from([
            "liquid",
            "add",
            "https://example.test/file",
            "--output",
            "file.bin",
        ])
        .unwrap();
        let Action::Add { policy, .. } = parsed.command else {
            panic!("add")
        };
        assert_eq!(
            policy.apply(TransferPolicy::default()),
            TransferPolicy::default()
        );
    }
    #[test]
    fn limits_and_mirrors_parsing_preserve_the_update_scope() {
        let parsed = Args::try_parse_from([
            "liquid",
            "limits",
            "set",
            "--host-streams",
            "3",
            "--global-rate",
            "0",
        ])
        .unwrap();
        let Action::Limits {
            action: Some(LimitsAction::Set { changes }),
        } = parsed.command
        else {
            panic!("limits set")
        };
        let current = GlobalLimits {
            global_streams: 17,
            host_bytes_per_second: Some(1024),
            ..GlobalLimits::default()
        };
        let edited = changes.apply(current);
        assert_eq!(edited.global_streams, 17);
        assert_eq!(edited.active_jobs, 4);
        assert_eq!(edited.host_streams, 3);
        assert_eq!(edited.host_bytes_per_second, Some(1024));
        assert_eq!(edited.global_bytes_per_second, None);
        for option in ["--active-jobs", "--volume-writers"] {
            for invalid in ["0", "65", "65536"] {
                assert!(
                    Args::try_parse_from(["liquid", "limits", "set", option, invalid]).is_err()
                );
            }
        }
        let id = Uuid::new_v4().to_string();
        let parsed = Args::try_parse_from(["liquid", "mirrors", &id]).unwrap();
        assert!(matches!(parsed.command, Action::Mirrors { urls, .. } if urls.is_empty()));
    }
    #[test]
    fn active_jobs_and_writers_allow_explicit_capacity_without_changing_defaults() {
        assert_eq!(GlobalLimits::default().active_jobs, 4);
        assert_eq!(GlobalLimits::default().volume_writers, 4);
        for value in ["1", "50", "64"] {
            let parsed = Args::try_parse_from([
                "liquid",
                "limits",
                "set",
                "--active-jobs",
                value,
                "--volume-writers",
                value,
            ])
            .unwrap();
            let Action::Limits {
                action: Some(LimitsAction::Set { changes }),
            } = parsed.command
            else {
                panic!("limits set")
            };
            let current = GlobalLimits {
                global_streams: 17,
                global_bytes_per_second: Some(8192),
                ..GlobalLimits::default()
            };
            let edited = changes.apply(current.clone());
            assert_eq!(edited.active_jobs, value.parse::<u16>().unwrap());
            assert_eq!(edited.volume_writers, value.parse::<u16>().unwrap());
            assert_eq!(edited.global_streams, current.global_streams);
            assert_eq!(
                edited.global_bytes_per_second,
                current.global_bytes_per_second
            );
            assert!(edited.validate().is_ok());
        }
    }
    #[test]
    fn replace_source_keeps_url_as_one_argument_and_supports_json() {
        let id = Uuid::new_v4().to_string();
        let url = "https://example.test/new?token=fixture-only";
        let parsed =
            Args::try_parse_from(["liquid", "replace-source", &id, url, "--json"]).unwrap();
        assert!(parsed.json);
        let Action::ReplaceSource {
            id: actual,
            url: supplied,
        } = parsed.command
        else {
            panic!("expected replace-source");
        };
        assert_eq!(actual.to_string(), id);
        assert_eq!(supplied, url);
        let parsed = Args::try_parse_from(["liquid", "renew-source", &id, url]).unwrap();
        assert!(
            matches!(parsed.command, Action::RenewSource { id: actual, url: supplied } if actual.to_string() == id && supplied == url)
        );
    }
}
