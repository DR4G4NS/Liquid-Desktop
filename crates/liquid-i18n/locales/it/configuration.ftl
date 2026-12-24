## Configuration. Missing translations use the English catalog.

configuration-common-conflict = La configurazione è cambiata. Aggiorna la revisione e richiedi una nuova anteprima prima di applicare le modifiche. La bozza è stata conservata. Codice: { $code }

configuration-common-preview-required = Richiedi al daemon un’anteprima della stessa modifica ed esaminala prima di applicarla. Codice: { $code }

configuration-common-profile-unavailable = Il profilo non è più disponibile. Conserva la bozza ed esamina i profili correnti prima di sceglierne un altro. Codice: { $code }

configuration-common-profile-in-use = Alcune code usano questo profilo. Prima di rimuoverlo, assegna a quelle code un altro profilo di trasferimento. Codice: { $code }

configuration-common-profile-capacity = È stato raggiunto il limite dei profili o della cronologia. Esamina i record conservati prima di creare un’altra richiesta. Codice: { $code }

configuration-common-invalid-profile = Usa un nome da 1 a 128 byte senza caratteri di controllo e opzioni valide per ogni campo. Codice: { $code }

configuration-common-directory = Controlla la cartella. Deve esistere e avere un percorso assoluto di al massimo 512 byte. Per ereditare la destinazione, la catena selezionata deve definire una cartella. Codice: { $code }

configuration-common-no-parent = Le impostazioni predefinite globali non hanno un livello superiore. Indica un valore esplicito. Profili e code possono ereditarlo. Codice: { $code }

configuration-common-job-busy = Metti in pausa l’operazione e attendi il completamento delle scritture in sospeso prima di modificarne le opzioni. Codice: { $code }

configuration-common-destination-started = Questo trasferimento ha già una destinazione. Conservala oppure crea un’altra richiesta per scaricare il contenuto in un altro file. Codice: { $code }

configuration-cli-directory = Cartella: { $value } ({ $origin })

configuration-cli-input = { $message } Controlla gli argomenti e riprova. Codice: { $code }

configuration-cli-invalid-directory = Cartella non valida

configuration-cli-invalid-destination = Destinazione non valida

configuration-cli-profile-unavailable = Profilo di trasferimento non disponibile

configuration-cli-no-parent = Le impostazioni predefinite globali non hanno un livello superiore

configuration-gui-another-draft-is-kept-and-shown-with-its-name-and = È presente un’altra bozza, identificata dal nome e dall’ID visualizzati. Salvala o scartala esplicitamente prima di aprire Profili.

configuration-gui-apply-mismatch = La risposta non corrisponde all’operazione e alla revisione indicate nella richiesta di applicazione. La modifica non è stata confermata. Conserva la bozza e controlla questo UUID.

configuration-gui-apply-this-preview = Applica questa anteprima

configuration-gui-back = Indietro

configuration-gui-back-keep-edit = Indietro, conserva le modifiche

configuration-gui-check-custom-fields-and-the-absolute-directory-inherit-differs-from = Controlla i campi personalizzati e la cartella assoluta. Ereditare è diverso dall’indicare esplicitamente che non c’è un limite o una cartella propria.

configuration-gui-configuration-saved-options-already-applied-to-jobs-and-batches-are = Configurazione salvata. Le operazioni e i gruppi conservano le opzioni già applicate.

configuration-gui-confirm-removal = Conferma la rimozione

configuration-gui-continue-editing = Continua a modificare

configuration-gui-daemon-preview = Anteprima del daemon

configuration-gui-discard-local-edit = Scarta le modifiche locali

configuration-gui-draft-changed-request-a-new-preview = La bozza è cambiata. Richiedi una nuova anteprima.

configuration-gui-draft-defaults = Impostazioni predefinite globali di trasferimento r{ $revision }

configuration-gui-draft-profile = Profilo di trasferimento «{ $name }» · { $identity }

configuration-gui-edit-profile = Modifica il profilo

configuration-gui-edit-transfer-profile = Modifica il profilo di trasferimento

configuration-gui-effective-job-options = Opzioni effettive dell’operazione

configuration-gui-finish-the-current-form-or-go-back-before-opening-another = Completa il modulo corrente o torna indietro prima di aprire un’altra configurazione. I valori sono stati conservati.

configuration-gui-global-transfer-defaults = Impostazioni predefinite globali di trasferimento

configuration-gui-invalid-options = Usa numeri interi. Sono ammessi da 1 a 64 flussi e velocità fino a 1 TiB/s espresse in byte/s. Un campo vuoto o 0 rimuove esplicitamente il limite proprio. Eredita usa il livello superiore.

configuration-gui-job-changed-draft-kept-refresh-this-uuid-revision-before-applying = L’operazione è cambiata. La bozza è stata conservata. Aggiorna la revisione di questo UUID prima di applicare le modifiche.

configuration-gui-job-identity = { $name } · { $id } r{ $revision }

configuration-gui-keep = Mantieni

configuration-gui-keep-preserves-value-and-origin-reset-takes-the-current-chain = Mantieni conserva il valore e l’origine. Reimposta usa la catena corrente. Personalizza crea un’eccezione. Esamina l’anteprima del daemon prima di applicare.

configuration-gui-new = nuovo

configuration-gui-new-profile = Nuovo profilo

configuration-gui-no-own-cap = Nessun limite proprio

configuration-gui-options-applied-with-revision-and-provenance-execution-was-not-restart = Opzioni applicate con registrazione della revisione e dell’origine. L’esecuzione non è stata riavviata.

configuration-gui-preview-effective-options = Mostra l’anteprima delle opzioni effettive

configuration-gui-preview-mismatch = L’anteprima non corrisponde all’UUID e alla revisione selezionati. Conserva i campi e richiedi un’altra anteprima.

configuration-gui-preview-policy = { $mode } · massimo { $streams } flussi · { $rate }

configuration-gui-profile-identity = { $id } r{ $revision }

configuration-gui-profile-is-no-longer-available-fields-are-kept-no-change = Il profilo non è più disponibile. I campi sono stati conservati e non è stata applicata alcuna modifica.

configuration-gui-profile-mode = { $mode } · massimo { $streams } flussi

configuration-gui-profile-summary = { $name } r{ $revision } · { $origins }

configuration-gui-profiles = Profili

configuration-gui-proposed-destination = Destinazione proposta: { $destination } · { $origin }

configuration-gui-reading-this-uuid-revision-edited-fields-are-kept = Lettura della revisione di questo UUID. I campi modificati sono stati conservati.

configuration-gui-refresh-revision-and-base-keep-fields = Aggiorna revisione e base conservando i campi

configuration-gui-remove-confirmation = Rimuovi il profilo «{ $name }» r{ $revision }. La rimozione viene rifiutata se una coda lo usa. I file e le operazioni vengono conservati.

configuration-gui-remove-profile-2 = Rimuovi profilo…

configuration-gui-reply-mismatch = La risposta non corrisponde a questa modifica della configurazione. Conserva la bozza e controlla la revisione prima di riprovare.

configuration-gui-revision-and-base-refreshed-name-keep-inherit-customize-choices-and = Revisione e base aggiornate. Il nome, le scelte Mantieni/Eredita/Personalizza e i relativi valori sono stati conservati. Verificali prima di salvare o richiedere un’altra anteprima.

configuration-gui-revision-inspected-keep-inherit-customize-and-values-are-kept-request = Revisione esaminata. Le scelte Mantieni/Eredita/Personalizza e i relativi valori sono stati conservati. Richiedi un’altra anteprima prima di applicare.

configuration-gui-save-configuration = Salva configurazione

configuration-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid = La lettura è terminata senza una risposta confermata. Aggiorna di nuovo questo UUID. I campi sono stati conservati e non è stata applicata alcuna modifica.

configuration-gui-the-read-was-superseded-by-a-newer-change-fields-are = Una modifica più recente ha superato la lettura. I campi sono stati conservati. Aggiorna di nuovo questo UUID prima di applicare.

configuration-gui-these-are-recipes-within-the-daemon-profile-they-do-not = Queste configurazioni riutilizzabili appartengono al profilo del daemon. Non creano processi né account. Modificarle o cambiare i valori predefiniti globali conserva le opzioni delle operazioni e dei gruppi già accettati.

configuration-gui-this-uuid-was-retired-draft-kept-no-executable-job-can = Il record di questo UUID è stato rimosso. La bozza è stata conservata, ma nessuna operazione eseguibile può ricevere queste opzioni.

configuration-gui-transfer-profile-name = Nome del profilo di trasferimento

configuration-gui-transfer-profiles = Profili di trasferimento

configuration-gui-use-a-1-128-byte-name-without-controls-and-valid = Usa campi validi e un nome da 1 a 128 byte senza caratteri di controllo.

configuration-gui-waiting-for-confirmation-the-form-is-kept = In attesa di conferma. Il modulo è stato conservato.

configuration-tui-n-new-e-edit-v-sources-x = n Nuovo  e Modifica  v Origini  x Rimuovi
    Esc Impostazioni  q Esci

configuration-tui-tab-save-refresh-discard-enter-choose-esc = Tab Salva/Aggiorna/Scarta  Invio Scegli
    Esc Conserva e torna alle Impostazioni

configuration-tui-x-confirm-removal-esc-keep = x Conferma rimozione  Esc Conserva

configuration-tui-up-down-scroll-esc-back = Su/Giù Scorri  Esc Indietro

configuration-tui-n-new-e-edit-v-sources-x-2 = n Nuovo  e Modifica  v Origini  x Rimuovi
    d Predefiniti  Esc Code  q Esci

configuration-tui-tab-fields-save-revision-enter-apply-inherit = Tab Campi/Salva/Revisione  Invio Applica
    inherit=livello superiore  0=illimitato  Esc Indietro

configuration-tui-x-confirm-removal-esc-back = x Conferma rimozione  Esc Indietro

configuration-tui-transfer-profiles = Profili di trasferimento

configuration-tui-transfer-defaults = Impostazioni predefinite di trasferimento

configuration-tui-transfer-profile = Profilo di trasferimento

configuration-tui-save = [ Salva ]

configuration-tui-refresh-revision-keep-fields = [ Aggiorna revisione e conserva i campi ]

configuration-tui-discard-edits-reload-observed = [ Scarta le modifiche e ricarica i valori consultati ]

configuration-tui-discard-edit-return-to-list = [ Scarta le modifiche e torna all’elenco ]

configuration-tui-a-apply-preview-esc-edit-up-down = a Applica anteprima  Esc Modifica
    Su/Giù Scorri

configuration-tui-tab-fields-preview-revision-enter-choose-keep = Tab Campi/Anteprima/Revisione  Invio Scegli
    keep=valore applicato  inherit=profilo di trasferimento  Esc Indietro

configuration-tui-apply-selected-fields-only = Applica solo i campi selezionati:

configuration-tui-input-invalid = Il testo è troppo lungo o contiene caratteri di controllo. Conserva la bozza e correggi il campo.

configuration-tui-fields-invalid = Usa inherit oppure indica la modalità, da 1 a 64 flussi o una velocità a partire da 0. Per la cartella usa inherit, none o un percorso assoluto. Correggi i campi.

configuration-tui-defaults-cannot-inherit = Le impostazioni predefinite globali non possono essere ereditate. Specifica esplicitamente modalità, flussi, velocità e cartella.

configuration-tui-profile-invalid = Usa un nome da 1 a 128 byte e campi validi. La bozza è stata conservata.

configuration-tui-preview-identity = L’identità dell’anteprima è inattesa. Aggiorna i dati e richiedi un’altra anteprima.

configuration-tui-refresh-timeout = È scaduto il tempo per aggiornare il record. Conserva le modifiche proposte e aggiorna di nuovo questo UUID.

configuration-tui-retired = Record rimosso. Conserva le modifiche proposte e consulta la ricevuta nella Libreria. Applica è disabilitato.

configuration-tui-refresh-identity = Il record aggiornato non corrisponde all’UUID e alla revisione consultati. Conserva le modifiche proposte e aggiorna di nuovo.

configuration-tui-acceptance-unproven = Lo stato corrente è stato verificato, ma l’accettazione originale non è confermata. Richiedi un’altra anteprima prima di applicare.

configuration-tui-patch-invalid = Usa keep, inherit o un valore. Per la cartella usa keep, inherit:nome o un percorso assoluto. Correggi i campi.

configuration-tui-inspection-technical = Impossibile leggere il record. Conserva la bozza e aggiorna questo UUID. Dettaglio tecnico, eventualmente abbreviato: { $detail }

configuration-tui-caps-stay = 0 = nessun limite proprio dell’operazione. I limiti globale, per host e per coda restano attivi.

configuration-tui-job-options-scope = Cartella: generazione 0, nessun artefatto. I limiti restano attivi.

configuration-tui-default-mode = Modalità

configuration-tui-default-streams = Flussi

configuration-tui-default-rate = Velocità dell’operazione (0=nessun limite proprio)

configuration-tui-default-directory = Cartella: none/percorso

configuration-tui-profile-name = Nome

configuration-tui-profile-mode = Modalità: inherit/auto/sequential/manual

configuration-tui-profile-streams = Flussi: inherit/1..64

configuration-tui-profile-rate = Velocità: inherit/0..

configuration-tui-profile-directory = Cartella: inherit/none/percorso

configuration-tui-patch-mode = Modalità: keep/inherit/valore

configuration-tui-patch-streams = Flussi: keep/inherit/1..64

configuration-tui-patch-rate = Velocità: keep/inherit/0..

configuration-tui-patch-directory = Cartella: keep/inherit:nome/percorso

configuration-tui-editor-revision = { $target } r{ $revision }

configuration-tui-record-revision = { $id } r{ $revision }

configuration-tui-policy-summary = { $mode } / { $streams } / { $rate }

configuration-tui-inspected-directory = Cartella: { $directory }

configuration-tui-no-directory = nessuna

configuration-tui-profile-row = { $name } r{ $revision }

configuration-tui-remove-confirmation = { $name }
    { $id } r{ $revision }
    Solo il profilo di trasferimento. Riassegna le code che lo utilizzano.

configuration-tui-preview-fields = [ Mostra anteprima dei campi selezionati ]

configuration-tui-preview-destination = Destinazione: { $destination }

configuration-tui-waiting = In attesa di conferma...

pc-term-status = { $phase } / r{ $revision } / epoca { $epoch }

pc-term-cohort = Gruppo: { $total } · In attesa: { $pending } · In pausa: { $paused }

pc-term-settled = Riprese: { $continued } · Ignorate: { $skipped }

pc-term-intent = Richiesta: { $action } { $id }

pc-term-refreshed = Stato aggiornato.

pc-term-confirmed = Operazione confermata. Esamina le operazioni ignorate prima di riprenderle singolarmente.

pc-term-indeterminate = Esito non confermato. F5 legge la ricevuta esatta senza ripetere la richiesta.

pc-term-await-barrier = Pausa in corso. In attesa del completamento delle scritture e pubblicazioni in sospeso.

pc-term-await-receipt = In attesa della ricevuta del daemon.

pc-term-discarded = Monitoraggio interrotto. L’operazione del daemon non è stata ripetuta né annullata. Controlla lo stato prima di eseguire un’altra azione.

pc-term-refresh-first = Esamina l’esito in sospeso e aggiorna lo stato prima di modificare il profilo.

pc-term-wait-barrier = Attendi il completamento delle operazioni in sospeso prima di proseguire.

pc-term-wait-ack = In attesa della ricevuta del daemon. Il completamento delle operazioni in sospeso non è ancora confermato.

pc-term-title = Liquid | Controllo del profilo

pc-term-unavailable = Stato non disponibile. Aggiorna.

pc-term-schedule-review = La pianificazione richiede una verifica. L’ammissione di nuove operazioni è bloccata. Premi Esc e poi F7 per verificarla o disattivarla. Il controllo manuale del profilo può restare aperto.

pc-term-stale = Ultimo stato rilevato. Aggiorna prima di intervenire.

pc-term-held = Le operazioni trattenute e le pause individuali mantengono le impostazioni correnti.

pc-term-may-skip = Alla ripresa, le operazioni che richiedono un intervento potrebbero essere ignorate.

pc-term-pause = Metti in pausa i trasferimenti del profilo

pc-term-continue = Riprendi il gruppo e riapri l’ammissione

pc-term-refresh = Aggiorna e riconcilia

pc-term-discard = Scarta la richiesta non confermata

pc-term-footer = Tab/Frecce Azione  Invio Applica  F5 Aggiorna
    Esc Indietro  PageUp/PageDown Informazioni

pc-term-help = Metti in pausa i trasferimenti dell’intero profilo e riprendi il gruppo di operazioni recuperabili.

pc-term-help-show = Mostra lo stato dell’ammissione, il completamento delle operazioni in sospeso e l’esito dell’ultima azione sul profilo.

pc-term-help-pause = Metti in pausa i trasferimenti attivi e blocca i nuovi avvii. Le operazioni trattenute restano come sono.

pc-term-help-continue = Riapri l’ammissione e riprendi solo le operazioni recuperabili del gruppo in pausa.

pc-term-help-request-id = UUID della richiesta. Se la risposta va persa, conserva anche --revision.

pc-term-help-revision = Revisione consultata del controllo del profilo. Se omessa, verrà letta una volta.

pc-term-unexpected = Risposta inattesa del controllo del profilo. Aggiorna lo stato prima di intervenire.

pc-term-reconcile = Consulta profile-control show e conserva questi argomenti:

pc-term-unconfirmed = Operazione sul profilo non confermata.

pc-term-keep-paused = Mantieni la pausa manuale

pc-term-keep-paused-scope = La pausa diventerà manuale. I trasferimenti resteranno in pausa all’apertura della prossima finestra pianificata.

browser-settings-title = Integrazione con il browser

browser-settings-description = Installazione dell’host e profilo associato

browser-gui-keyboard = Tab passa da un’azione all’altra · F5 aggiorna · Esc torna alle Impostazioni

browser-tui-help = F5 Aggiorna · Su/Giù Scorri · Esc Indietro

browser-cli-help-status = Verifica l’installazione locale dell’host senza avviare il daemon.

browser-status-loading = Verifica dell’installazione in corso…

browser-status-idle = Seleziona Aggiorna per verificare l’installazione locale.

browser-status-refresh = Aggiorna

browser-phase-unsupported = La diagnostica dell’host non è disponibile su questa piattaforma.

browser-phase-absent = L’host di Liquid non è installato per questo utente.

browser-phase-partial = L’installazione dell’host è incompleta.

browser-phase-installed = I file di installazione dell’host sono stati verificati.

browser-phase-conflict = Nell’installazione dell’host ci sono file in conflitto.

browser-phase-removing = La rimozione dell’host è in sospeso.

browser-role-executable = Eseguibile dell’host

browser-role-chromium = Manifest di Chromium

browser-role-firefox = Manifest di Firefox

browser-role-binding = Associazione al profilo

browser-state-missing = mancante

browser-state-owned = verificato

browser-state-foreign = esterno a questa installazione

browser-state-modified = modificato

browser-artifact-line = { $role } · { $state }

browser-profile-matches = L’host è associato al profilo corrente.

browser-profile-differs = L’host è associato a un altro profilo.

browser-environment-matches = L’host usa la cartella dati corrente.

browser-environment-differs = L’host usa un’altra cartella dati.

browser-next-absent = Controlla i percorsi e i permessi con liquid-native-install plan.

browser-next-partial = Esegui liquid-native-install doctor prima di riparare l’installazione usando il relativo ID.

browser-next-installed = Apri l’estensione nel browser associato per verificare la connessione.

browser-next-conflict = Esegui liquid-native-install doctor per identificare il file in conflitto.

browser-next-removing = Esegui liquid-native-install doctor e completa la rimozione con l’ID originale dell’installazione.

browser-error-busy = È in corso un’operazione. Aggiorna al termine.

browser-error-profile = Seleziona un profilo di Liquid valido.

browser-error-installation = Impossibile convalidare il record di installazione. Consulta la diagnostica di liquid-native-install doctor.

browser-error-permission = Accesso all’installazione negato. Controlla i permessi del tuo utente.

browser-error-unavailable = La diagnostica locale non è disponibile. Prova ad aggiornare di nuovo.

browser-status-last = Ultima verifica riuscita

browser-settings-local-group = Impostazioni locali

browser-setup-plan = Esamina l’installazione

browser-setup-apply = Conferma l’installazione

browser-setup-review-removal = Esamina la rimozione

browser-setup-remove = Conferma la rimozione

browser-setup-intake = Cartella di destinazione dei collegamenti del browser

browser-setup-cancel = Scarta

browser-setup-unsupported = Per registrare l’host da Liquid occorre un programma di installazione compatibile con questa piattaforma.

browser-setup-invalid-profile = Seleziona un profilo valido prima di preparare la registrazione.

browser-setup-invalid-directory = Scegli il percorso assoluto di una cartella esistente.

browser-setup-host-missing = Installa liquid-native-host nella stessa cartella dell’eseguibile di Liquid ed esamina di nuovo l’installazione.

browser-setup-busy = È in corso un’operazione di registrazione. Attendi che termini e aggiorna lo stato.

browser-setup-changed = Controlla il profilo, i file e la diagnostica dell’host. Esamina una nuova anteprima prima di confermare.

browser-setup-unavailable = Impossibile registrare l’host per questo utente. Controlla i permessi e aggiorna lo stato.

browser-setup-receive = Il profilo { $profile } riceverà i collegamenti in { $path }.

browser-setup-targets = File che Liquid registrerà per questo utente

browser-setup-path = { $path }

browser-setup-review-apply = Conferma per registrare l’host e i suoi due manifest nei percorsi indicati.

browser-setup-plan-id = Hash del piano: { $id }

browser-setup-review-remove = Conferma la rimozione dei quattro file gestiti dell’installazione { $id }. Le operazioni e i download verranno conservati.

browser-setup-installed = Host registrato. Apri l’estensione nel browser per verificare la connessione.

browser-setup-removed = La registrazione dell’host è stata rimossa per questo utente.
