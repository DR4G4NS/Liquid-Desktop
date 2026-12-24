## Queues. Missing translations use the English catalog.

queues-common-conflict = I dati sono cambiati dopo la selezione. Aggiorna la revisione o l’anteprima, conserva la bozza e conferma di nuovo. ({ $code })

queues-common-unavailable = La coda non è più disponibile. Aggiorna l’elenco e selezionane un’altra. Le operazioni e i file sono stati conservati. ({ $code })

queues-common-protected = La coda General non può essere rimossa. Puoi modificarla o creare un’altra coda. ({ $code })

queues-common-in-use = Alcune operazioni o righe in attesa usano questa coda. Sposta le operazioni o cambia la coda dei gruppi in attesa prima di rimuoverla. I file saranno conservati. ({ $code })

queues-common-capacity = È stato raggiunto il limite di 32 code attive. Rimuovi una coda inutilizzata. La coda General viene conservata. ({ $code })

queues-common-history-capacity = È stato raggiunto il limite di 4096 richieste registrate per le code. Usa un altro profilo. Le chiavi precedenti vengono conservate. ({ $code })

queues-common-invalid = Controlla il nome da 1 a 128 byte, il limite da 1 a 64 operazioni e il percorso assoluto della cartella. ({ $code })

queues-common-directory = Controlla la cartella di destinazione o le sue impostazioni di ereditarietà prima di accettare. ({ $code })

queues-common-intention-conflict = Questa chiave identifica altri parametri. Esamina la richiesta precedente o preparane esplicitamente una nuova. ({ $code })

queues-common-ambiguous = Sono presenti sia personalizzazioni complete sia personalizzazioni per campo. Usa una sola rappresentazione delle opzioni. ({ $code })

queues-common-public-diagnostic = { $guidance }
    Messaggio pubblico: { $message }
    Azione di ripristino: { $action }
    { $notice }

queues-common-summary = { $id } r{ $revision } { $name } · { $active }/{ $limit } attive · { $waiting } in attesa · { $held } trattenute · { $aggregate }

queues-common-heading = { $id } r{ $revision } { $name }

queues-common-admission = Priorità di ammissione: { $priority } · Numero massimo di operazioni attive: { $limit }

queues-common-directory-intent = Cartella configurata per le nuove operazioni accettate: { $directory }

queues-common-profile = Profilo di trasferimento di base: { $profile }

queues-common-global-base = Globale

queues-common-inherit = Ereditato. Consulta l’anteprima delle opzioni effettive.

queues-common-policy-intent = Configurazione per operazione: { $mode } / { $streams } flussi / { $rate }

queues-common-consequences = La priorità e il limite delle operazioni attive regolano l’ammissione. La velocità del profilo di trasferimento vale per la singola operazione. Il limite della coda è condiviso dai download HTTP della coda, inclusi quelli attivi. Modificarlo conserva le impostazioni delle singole operazioni.

queues-cli-input = { $message } ({ $code })

queues-cli-input-action = Controlla gli argomenti e riprova.

queues-cli-invalid-directory = Cartella non valida.

queues-cli-unavailable = Coda non disponibile.

queues-cli-effective = Criterio effettivo per le nuove operazioni accettate: { $mode } / { $streams } flussi / { $rate }

queues-cli-removed = Coda rimossa. Le operazioni e i file sono stati conservati: { $id }

queues-cli-help-about = Code di Liquid per questo profilo. Tutte le interfacce usano lo stesso daemon.

queues-cli-help-list = Elenca le code e i conteggi osservati.

queues-cli-help-inspect = Esamina le opzioni configurate ed effettive senza modificarle.

queues-cli-help-create = Crea una coda con una richiesta ripetibile senza avviare operazioni.

queues-cli-help-edit = Modifica la configurazione indicando una revisione esplicita.

queues-cli-help-remove = Rimuovi una coda senza operazioni né righe in attesa e conserva i file.

queues-cli-help-assign = Modifica la coda o la priorità di un’operazione ferma conservandone la destinazione.

queues-cli-help-id = UUID canonico dell’operazione o della coda indicata.

queues-cli-help-name = Nome della coda, da 1 a 128 byte in UTF-8.

queues-cli-help-revision = Revisione consultata della coda o dell’operazione. In caso di conflitto la bozza viene conservata.

queues-cli-help-queue-revision = Revisione consultata della coda di destinazione.

queues-cli-help-priority = Priorità di ammissione: low, normal o high. La priorità non assegna larghezza di banda.

queues-cli-help-active = Limite da 1 a 64 operazioni attive. Le operazioni che occupano già un posto non vengono interrotte.

queues-cli-help-directory = Cartella per le nuove operazioni accettate. I file già accettati non vengono spostati.

queues-cli-help-profile = UUID del profilo di trasferimento usato come base.

queues-cli-help-key = UUID di questa richiesta di creazione. Mantieni gli stessi parametri quando la ripeti.

queues-cli-help-no-directory = Indica esplicitamente l’assenza di una cartella senza ereditarla.

queues-cli-help-inherit-directory = Torna a ereditare la cartella della configurazione di base.

queues-cli-help-global = Rimuovi l’associazione al profilo e usa la base globale.

queues-cli-help-inherit-policy = Eredita i campi del criterio. L’assegnazione riapplica il criterio e conserva la destinazione.

queues-cli-help-mode = Modalità canonica: auto, sequential o manual. I valori trasmessi restano invariati.

queues-cli-help-streams = Limite da 1 a 64 flussi per operazione. La modalità auto misura il parallelismo che porta un vantaggio.

queues-cli-help-rate = Byte/s per operazione. Con 0 l’operazione non ha un limite proprio e rimangono attivi i limiti dei livelli superiori.

queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept = Coda e priorità applicate all’operazione. La destinazione è stata conservata.

queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie = Lo stato corrente è stato verificato, ma la richiesta originale resta priva di conferma. Controlla la coda e la priorità prima di applicare di nuovo.

queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin = Connessione ristabilita. La selezione è stata conservata. Esamina lo stato corrente dell’operazione prima di applicare di nuovo. La richiesta originale resta priva di conferma.

queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to = Connessione ristabilita. La bozza è stata conservata. Esamina la coda e salva di nuovo per riconciliare lo stato.

queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before = Revisione dell’UUID esaminata. La coda e la priorità scelte sono state conservate. Controllale prima di applicare.

queues-gui-the-job-changed-after-the-read-or-is-still-active-selection = L’operazione è cambiata dopo la lettura o è ancora attiva. La selezione è stata conservata. Aggiorna questo UUID quando l’operazione è stabile, prima di applicare.

queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept = Il record di questo UUID è stato rimosso. La selezione è stata conservata, ma nessuna operazione eseguibile può riceverla.

queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again = La lettura è terminata senza una risposta confermata. Aggiorna di nuovo questo UUID. La coda e la priorità sono state conservate e non è stata applicata alcuna modifica.

queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an = L’anteprima non ha una cartella. Scegli una destinazione personalizzata o configura una cartella ereditabile.

queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft = L’anteprima non corrisponde alla selezione. Richiedine un’altra. La bozza è stata conservata.

queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy = Coda salvata. Le operazioni esistenti conservano la destinazione e il criterio applicato.

queues-gui-queue-removed-no-files-were-deleted = Coda rimossa. Nessun file è stato eliminato.

queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to = Usa un nome da 1 a 128 byte, una cartella assoluta con un percorso fino a 4096 byte e un limite da 1 a 64 operazioni attive. Per un criterio personalizzato indica da 1 a 64 flussi e una velocità intera in byte al secondo.

queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was = La coda non è più disponibile. I campi sono stati conservati e non è stata applicata alcuna modifica.

queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri = Revisione e base aggiornate. Il nome, la priorità, il limite, il profilo di trasferimento e le eccezioni modificati sono stati conservati. Salva per applicare questi campi alla revisione corrente.

queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept = Lettura della revisione di questo UUID. La coda e la priorità sono state conservate.

queues-gui-edit-queue-and-inheritance = Modifica la coda e l’ereditarietà

queues-gui-name = Nome

queues-gui-active-job-ceiling-1-64 = Limite delle operazioni attive (1–64)

queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree = La priorità e il limite riguardano le ammissioni successive. Le operazioni attive non vengono interrotte. La cartella e il criterio si applicano solo alle nuove operazioni accettate o su nuova applicazione esplicita.

queues-gui-reusable-transfer-profile = Profilo di trasferimento riutilizzabile

queues-gui-no-recipe-global-base = Nessun profilo di trasferimento: usa la base globale

queues-gui-save-queue = Salva la coda

queues-gui-back = Indietro

queues-gui-refresh-revision-and-base-keep-fields = Aggiorna revisione e base conservando i campi

queues-gui-admission-priority = Priorità di ammissione

queues-gui-queues = Code

queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture = Gruppi di questo profilo del daemon. Il limite globale resta attivo. Le acquisizioni conservano le opzioni applicate anche dopo successive modifiche alla coda.

queues-gui-waiting-for-daemon-confirmation-draft-kept = In attesa della conferma del daemon. La bozza è stata conservata.

queues-gui-remove-queue = Rimuovi la coda

queues-gui-confirm-removal = Conferma la rimozione

queues-gui-queue-changed-review-it-again-before-removal = La coda è cambiata. Esaminala di nuovo prima di rimuoverla.

queues-gui-new-queue = Nuova coda

queues-gui-back-to-links = Torna a Collegamenti

queues-gui-back-to-downloads = Torna a Download

queues-gui-transfer-profiles = Profili di trasferimento…

queues-gui-no-own-cap-aggregate-ceilings-still-apply = Nessun limite proprio. Restano attivi i limiti complessivi

queues-gui-no-default-directory = Nessuna cartella predefinita

queues-gui-edit-queue = Modifica la coda

queues-gui-apply-to-job = Applica all’operazione

queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before = La revisione dell’operazione è cambiata o non è confermata. Aggiorna questo UUID prima di applicare. La selezione è stata conservata.

queues-gui-refresh-job-revision-keep-selection = Aggiorna la revisione dell’operazione conservando la selezione

queues-gui-replace-directories-of-all-pending-entries = Sostituisci le cartelle di TUTTE le voci in attesa

queues-gui-keep-every-pending-destination = Conserva tutte le destinazioni in attesa

queues-gui-destination-inherit-queue-directory = Destinazione: eredita la cartella della coda

queues-gui-destination-custom-path = Destinazione: percorso personalizzato

queues-gui-review-selection-in-links = Esamina la selezione in Collegamenti

queues-gui-use-when-adding = Usa al momento dell’aggiunta

queues-gui-general-with-explicit-options = General con opzioni esplicite

queues-gui-row = { $name } · { $active } attive · { $waiting } in attesa · { $held } trattenute

queues-gui-details = { $name } r{ $revision } · limite di operazioni attive: { $active } · priorità della coda: { $priority }

queues-gui-effective-policy = { $origin } · { $mode } · massimo { $streams } flussi

queues-gui-rate = Velocità effettiva del profilo di trasferimento per operazione: { $rate }

queues-gui-directory-value = Cartella: { $directory }

queues-gui-remove-confirmation = Rimuovi la coda «{ $name }» r{ $revision }. È possibile solo se nessuna operazione vi fa riferimento. Nessun file verrà eliminato.

queues-gui-assignment-scope = Applica all’operazione «{ $name }». Il limite condiviso della nuova coda entrerà in vigore al trasferimento successivo. Il criterio, le origini e la destinazione rimangono invariati.

queues-gui-observation-unavailable = Nessun dato aggiornato per Code. Le modifiche locali sono state conservate. Attendi una lettura valida dal daemon prima di applicarle.

queues-gui-observation-last-known = Sono visualizzate le ultime code e configurazioni di trasferimento note. Le modifiche locali sono state conservate. Attendi dati aggiornati dal daemon prima di applicarle.

queues-tui-input-too-long-or-contains-controls = Testo troppo lungo o con caratteri di controllo

queues-tui-revision-refreshed-visible-fields-are-kept-save = Revisione aggiornata. I campi modificati sono stati conservati. Controllali e salva per applicarli.

queues-tui-check-name-low-normal-high-priority-jobs1 = Controlla nome, priorità low/normal/high, limite da 1 a 64 operazioni attive, cartella e configurazione inherit/custom con valori validi per modalità, flussi e velocità.

queues-tui-n-new-e-edit-v-sources-p = n Nuova  e Modifica  v Origini  p Profili
    x Rimuovi  Ctrl+D Predefiniti  d Download

queues-tui-tab-fields-save-revision-enter-apply-esc = Tab Campi/Salva/Revisione  Invio Applica
    Esc Indietro  Ctrl+U Cancella

queues-tui-x-confirm-removal-esc-enter-back = x Conferma rimozione  Esc/Invio Indietro

queues-tui-up-down-scroll-esc-back = Su/Giù Scorri  Esc Indietro

queues-tui-daemon-supplied-no-field-sources-refresh = Il daemon non ha indicato le origini dei campi. Aggiorna.

queues-tui-admission-priority-not-bandwidth = Priorità di ammissione, senza assegnazione di larghezza di banda.

queues-tui-waiting = in attesa

queues-tui-waiting-for-daemon-queues = In attesa delle code del daemon...

queues-tui-remove-configuration-only-reassign-jobs-first-if = Rimuovi solo la configurazione. Se restano operazioni, assegnale prima a un’altra coda. La coda General viene conservata.

queues-tui-profile-unavailable = Profilo non disponibile

queues-tui-selected-profile = Profilo selezionato

queues-tui-arrows-cycle-none-uses-global-defaults = Usa le frecce per cambiare. Con none vengono usate le impostazioni predefinite globali.

queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new = Priorità/limite: prossime ammissioni.
    Cartella/criterio: nuove operazioni accettate.
    Le operazioni attive continuano. inherit=profilo di trasferimento.

queues-tui-waiting-for-confirmation = In attesa di conferma...

queues-tui-queue = Coda

queues-tui-unavailable = non disponibile

queues-tui-priority = Priorità

queues-tui-policy = Criterio

queues-tui-inherit-queue-values = Eredita i valori della coda

queues-tui-use-form-policy = Usa il criterio del modulo

queues-tui-keep-applied-policy = Conserva il criterio applicato

queues-tui-directories = Cartelle

queues-tui-replace-all-pending-directories = Sostituisci TUTTE le cartelle in attesa

queues-tui-keep-every-pending-destination = Conserva tutte le destinazioni in attesa

queues-tui-destination = Destinazione

queues-tui-field-name-in-inherited-directory = Campo = nome nella cartella ereditata

queues-tui-explicit-form-path = Percorso esplicito del modulo

queues-tui-destination-and-file-are-preserved = La destinazione e il file vengono conservati

queues-tui-accept-preview = [ Accetta anteprima ]

queues-tui-apply = [ Applica ]

queues-tui-preview = [ Anteprima ]

queues-tui-refresh-revisions-keep-options = [ Aggiorna revisioni e conserva le opzioni ]

queues-tui-explicit-general-no-inheritance = [ General esplicita, senza ereditarietà ]

queues-tui-pending-options-confirm-afterward = Opzioni in attesa. Conferma in seguito.

queues-tui-local-capture-choosing-queue-does-not-create = Acquisizione locale. La scelta della coda non crea l’acquisizione.

queues-tui-new-download-choosing-queue-does-not-add = Nuovo download. La scelta della coda non aggiunge il download.

queues-tui-preview-to-see-resolved-values-and-sources = Esamina l’anteprima per vedere i valori effettivi e le loro origini.

queues-tui-custom = Personalizzato

queues-tui-every-pending-destination-is-kept = Tutte le destinazioni in attesa vengono conservate

queues-tui-no-inheritable-directory = Nessuna cartella da ereditare

queues-tui-enter-accept-v-sources-per-field = Invio Accetta · v Origini per campo

queues-tui-esc-then-o-preview-apply-reset = Esc e poi O: anteprima di Applica/Reimposta

queues-tui-arrows-space-changes-tab-selects-action = Frecce/Spazio Modifica · Tab Seleziona azione

queues-tui-confirmed = Ricevuta confermata.

queues-tui-observation-required = Nessuna osservazione corrente valida. Conserva la bozza e attendi l’elenco del daemon prima di aggiornare la revisione.

queues-tui-catalog-current = Elenco corrente del daemon.

queues-tui-catalog-last-known = Ultimo elenco noto. Le revisioni non sono state aggiornate.

queues-tui-catalog-unavailable = Elenco non disponibile. Attendi il daemon.

queues-tui-list-row = { $name }  { $active }/{ $limit }  { $waiting } in attesa

queues-tui-global = Globale

queues-tui-field-name = Nome

queues-tui-field-priority = Priorità low/normal/high

queues-tui-field-active = Operazioni attive 1..64

queues-tui-field-directory = Cartella: inherit/none/percorso

queues-tui-field-policy = Criterio inherit/custom

queues-tui-field-mode = Modalità: inherit/auto/sequential/manual

queues-tui-field-streams = Flussi: inherit/1..64

queues-tui-field-rate = Velocità dell’operazione: inherit/0=nessun limite proprio

queues-tui-field-profile = Profilo none/UUID (frecce)

queues-tui-save = [ Salva ]

queues-tui-refresh-revision = [ Aggiorna revisione e conserva i campi ]

queues-tui-refresh-timeout = È scaduto il tempo per aggiornare il record. Conserva la selezione e aggiorna di nuovo questo UUID.

queues-tui-record-retired = Record rimosso. Conserva la selezione modificata e controlla la ricevuta nella Libreria. L’assegnazione è disabilitata.

queues-tui-refresh-mismatch = L’aggiornamento del record non corrisponde all’UUID e alla revisione consultati. Conserva la selezione e aggiorna di nuovo.

queues-tui-original-unproven = Lo stato corrente è stato verificato, ma l’accettazione originale non è confermata. Controlla prima di applicare di nuovo.

queues-tui-preview-mismatch = L’identità dell’anteprima è inattesa. Aggiorna i dati e richiedi un’altra anteprima.

queues-tui-technical-error = Impossibile completare l’operazione. Conserva le modifiche e controlla lo stato prima di riprovare. Dettaglio tecnico, eventualmente abbreviato: { $detail }

queues-tui-diagnostic-title = Diagnostica dell’operazione. Bozza conservata

queues-tui-diagnostic-help = Su/Giù Scorri · v/Esc/Invio Indietro senza applicare

queues-tui-diagnostic-open = v Mostra la diagnostica completa e conserva le modifiche

queues-common-aggregate = Velocità condivisa della coda: { $rate }

queues-common-no-queue-cap = Nessun limite per la coda

queues-common-rate-entry-error = Limite della coda: indica un numero intero da 0 a 1099511627776 B/s. Usa 0 per rimuovere il limite condiviso.

queues-common-invalid-rate = La velocità condivisa della coda non è valida. Indica da 1 a 1099511627776 B/s oppure rimuovi il limite. ({ $code })

queues-common-rate-field = Limite della coda (B/s, 0 = nessuno)

queues-common-rate-scope = Tutti i download HTTP attivi di questa coda condividono questo limite. Gli altri limiti restano attivi.

queues-cli-help-aggregate-rate = Limite condiviso dei dati HTTP per questa coda in byte/s. Usa 0 per rimuoverlo. Vale per i trasferimenti attivi e futuri.
