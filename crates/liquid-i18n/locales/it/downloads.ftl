downloads-link-archive-file = Incolla il link diretto al file o scegli un file dalla raccolta in Collegamenti.
downloads-link-gofile = Copia il link di download diretto del file da GoFile e incollalo qui.
downloads-link-onefichier = Attendi o completa la verifica su 1fichier e incolla il link per il download.
downloads-gui-other = Altre opzioni
downloads-link-invalid = Incolla il link completo del file.
downloads-link-single = Usa un link pubblico a un solo file senza password.
downloads-link-mega-key = Copia il link MEGA completo con la chiave dopo #.
downloads-link-private = Apri il link nel browser e verifica che il download sia consentito senza accedere.
downloads-link-quota = Il sito ha limitato i download. Riprova più tardi.
downloads-link-temporary = MEGA non disponibile. Riprova più tardi.
downloads-link-integrity = Il file non corrisponde al link MEGA. Verifica il link e ripeti il download.
## Downloads. Missing translations use the English catalog.

downloads-section-downloads = Download

downloads-section-links = Collegamenti

downloads-section-queues = Code

downloads-section-automations = Automazioni

downloads-section-settings = Impostazioni

downloads-section-library = Libreria

downloads-state-held = Salvato in coda

downloads-state-queued = In coda

downloads-state-transferring = Download in corso

downloads-state-pausing = Sospensione in corso

downloads-state-paused = In pausa

downloads-state-cancelling = Annullamento in corso

downloads-state-finalizing = Completamento in corso

downloads-state-completed = Completato

downloads-state-cancelled = Annullato

downloads-state-failed = Non riuscito

downloads-state-interrupted = Interrotto

downloads-control-start = Avvia

downloads-control-pause = Metti in pausa

downloads-control-resume = Riprendi

downloads-control-retry = Riprova

downloads-control-cancel = Annulla

downloads-control-renew-source = Rinnova sorgente

downloads-control-replace-source = Sostituisci sorgente

downloads-control-set-policy = Applica criterio

downloads-control-set-mirrors = Applica mirror

downloads-control-set-job-queue = Assegna coda

downloads-control-apply-job-options = Applica opzioni

downloads-phase-awaiting-ack = In attesa della conferma di ricezione

downloads-phase-awaiting-barrier = In attesa della persistenza delle scritture

downloads-phase-indeterminate = Esito non confermato. Esamina lo stato attuale.

downloads-phase-settled = Stato confermato

downloads-phase-rejected = Richiesta rifiutata

downloads-phase-reconciled = Stato esaminato. L'ammissione originale non è comprovata.

downloads-mode-auto = Automatico

downloads-mode-sequential = Sequenziale

downloads-mode-manual = Manuale

downloads-verification-not-requested = Nessun riferimento esterno per la verifica

downloads-verification-pending = Confronto SHA-256 in attesa

downloads-verification-matched = Corrisponde al riferimento fornito

downloads-verification-mismatch = Non corrisponde al riferimento fornito

downloads-reason-abbreviated = Dettaglio pubblico della metrica abbreviato. Il record privato è conservato.

downloads-reason-sequential = Un flusso durante l'avvio o il trasferimento sequenziale

downloads-reason-measuring = Misurazione in corso prima di aumentare i flussi

downloads-reason-exploring = Prova con più flussi. L'aumento sarà mantenuto solo se si misura un vantaggio.

downloads-reason-gain-confirmed = Più flussi hanno migliorato la velocità in due finestre di misurazione

downloads-reason-no-gain = Riduzione: più flussi non hanno prodotto un vantaggio misurabile

downloads-reason-errors = Riduzione dovuta a errori di trasferimento

downloads-reason-disk = In attesa del processo di scrittura e dei suoi punti di ripresa

downloads-reason-writer-observed = Rilevata un'attesa di scrittura. Verifica della sua persistenza.

downloads-reason-rate = In attesa di capacità di trasferimento o della fine di una restrizione del server

downloads-reason-resource = Limitazione dovuta alle risorse condivise disponibili

downloads-reason-remaining = I dati rimasti non giustificano ulteriori flussi

downloads-reason-manual = Massimo configurato, soggetto ai limiti condivisi

downloads-reason-cooling = In attesa prima di provare nuovi aumenti

downloads-reason-unknown = Misurazioni insufficienti

downloads-resume-held = Salvato in coda, in attesa di Avvia. Il server non è stato contattato e non è stato creato alcun file.

downloads-resume-candidate = Ripresa possibile. Il motore controllerà il file e la versione sul server prima di riutilizzare i byte.

downloads-resume-unavailable = Nessun punto salvato disponibile per la ripresa. Per ricominciare da zero occorre un'azione esplicita.

downloads-error-technical = Dettaglio tecnico, eventualmente abbreviato: { $detail }. Controlla lo stato prima di intervenire di nuovo.

downloads-cli-field = { $label }: { $value }

downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }

downloads-cli-unknown = sconosciuto

downloads-cli-unlimited = Illimitato

downloads-cli-queue-priority = Coda e priorità

downloads-cli-applied-policy = Criterio applicato

downloads-cli-applied-directory = Cartella applicata

downloads-cli-destination = Destinazione

downloads-cli-origin = Origine

downloads-cli-durable-bytes = Byte salvati su disco

downloads-cli-generation = Generazione

downloads-cli-policy = Modalità: { $mode } · Limite dei flussi: { $streams } · Limite di velocità dell'attività: { $rate }

downloads-cli-metrics = Velocità utile: { $rate } · Flussi attivi: { $streams } · Tempo rimanente: { $eta }

downloads-cli-engine-decision = Decisione del motore

downloads-cli-mirrors = Mirror (riavvio da zero, riferimento SHA-256 conservato)

downloads-cli-verification = Verifica

downloads-cli-reference = SHA-256 di riferimento fornito

downloads-cli-calculated = SHA-256 calcolato

downloads-cli-fingerprint-only = Impronta locale, senza confronto con un riferimento.

downloads-cli-no-authenticity = La corrispondenza conferma l'uguaglianza con il riferimento fornito, senza provarne l'autenticità.

downloads-error-conflict = Il lavoro è cambiato dall’ultima lettura. Aggiorna i dettagli e verifica l’azione prima di inviare una nuova richiesta. Codice: { $code }.

downloads-error-state = Questa azione non è disponibile nello stato attuale. Aggiorna i dettagli e conserva la richiesta originale finché non ne conosci l’esito. Codice: { $code }.

downloads-error-not-found = La voce non è più disponibile. Aggiorna il catalogo. Questo risultato non crea né riavvia un download. Codice: { $code }.

downloads-error-resume = Al momento non è possibile confermare che la ripresa sia sicura. Controlla lo stato e le porzioni già salvate su disco prima di decidere se ricominciare da zero. Codice: { $code }.

downloads-error-integrity = La verifica di integrità ha rilevato una differenza. Conserva i dati e controlla il file e il riferimento prima di riprendere o ricominciare. Codice: { $code }.

downloads-error-resource-unavailable = Il server non ha trovato il file. Verifica il collegamento originale e usa Cambia collegamento per sostituirlo. Codice: { $code }.

downloads-error-network = Il trasferimento non ha potuto proseguire. Controlla la connessione e lo stato confermato prima di riprovare. L’avanzamento visualizzato non garantisce che i byte siano già salvati su disco. Codice: { $code }.

downloads-error-destination = La destinazione esiste già e non sarà sovrascritta. Scegli un’altra destinazione o esamina il file esistente prima di procedere. Codice: { $code }.

downloads-error-storage = Non è stato possibile confermare un’operazione di archiviazione. Riavvia il daemon per riconciliare lo stato, poi controlla disco e permessi prima di riprendere. Codice: { $code }.

downloads-cli-schedule-review = La pianificazione richiede una verifica e le nuove ammissioni sono bloccate. Usa schedule get o schedule disable. Il controllo manuale del profilo può restare disponibile.

downloads-cli-control-view = Vista di controllo: residenti / record: { $resident } / { $total } · Attive: { $active }

downloads-cli-resident-only = Questo elenco contiene solo le attività residenti. Usa liquid jobs list per sfogliare il catalogo completo.

downloads-cli-empty = Nessun download. Usa liquid add o liquid tui.

downloads-cli-accepted = Operazione accettata.

downloads-cli-all = Tutti

downloads-cli-catalog = Catalogo: { $shown } / { $total } · Stato: { $filter } · Coda: { $queue }

downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }

downloads-cli-search = Ricerca letterale

downloads-cli-older = Meno recenti

downloads-cli-newer = Più recenti

downloads-cli-help-add = Aggiungi un download HTTP/HTTPS al demone del profilo.

downloads-cli-help-list = Consulta le attività residenti e lo stato di controllo. Usa jobs list per sfogliare il catalogo.

downloads-cli-help-inspect = Consulta i dettagli e lo stato confermato di un'attività tramite UUID.

downloads-cli-help-start = Avvia esplicitamente una voce salvata in coda.

downloads-cli-help-pause = Richiedi la pausa e la persistenza delle scritture. La sola ricevuta non conferma lo stato In pausa.

downloads-cli-help-resume = Richiedi la ripresa con nuova convalida del file e del server.

downloads-cli-help-retry = Riavvia esplicitamente da zero.

downloads-cli-help-cancel = Annulla l'attività conservando il materiale in base allo stato.

downloads-cli-help-jobs = Sfoglia il catalogo per pagine o esamina un'azione per revisioni specifiche dei download.

downloads-cli-help-jobs-list = Consulta fino a 32 attività per pagina con filtri, ricerca e cursori.

downloads-tui-waiting-for-daemon-confirmation = In attesa della conferma del demone.

downloads-tui-waiting-for-the-write-barrier-no-final = In attesa della persistenza delle scritture. Lo stato finale non è ancora confermato.

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = Risultato indeterminato. F5 esamina lo stesso UUID. Non ripetere ancora l'azione.

downloads-tui-current-state-inspected-the-original-acceptance-is = Stato attuale esaminato. L'ammissione originale non è confermata.

downloads-tui-add-download = Aggiungi download

downloads-tui-details = Dettagli

downloads-tui-recovering-inspection-is-available-wait-before-changing = Ripristino in corso. Puoi esaminare le attività. Attendi prima di modificarle.

downloads-tui-waiting-for-confirmation = In attesa di conferma...

downloads-tui-pausing-saving-pending-writes = Messa in pausa e salvataggio delle scritture in sospeso…

downloads-tui-s-start = s Avvia

downloads-tui-p-pause = p Metti in pausa

downloads-tui-r-resume = r Riprendi

downloads-tui-r-restart = R Ricomincia

downloads-tui-u-change-link = u Cambia collegamento

downloads-tui-o-o-policy = o/O Criterio

downloads-tui-v-queue = v Coda

downloads-tui-m-mirrors = m Mirror

downloads-tui-c-cancel = c Annulla

downloads-tui-the-profile-is-recovering-keep-the-draft = Il profilo è in fase di ripristino. Mantieni la bozza e attendi. È ancora possibile esaminare i record.

downloads-tui-the-record-is-retired-keep-the-draft = Il record è stato ritirato dalla cronologia. Mantieni la bozza ed esamina la ricevuta nella libreria.

downloads-tui-record-continuity-was-lost-inspect-this-uuid = La continuità del record è stata persa. Esamina questo UUID prima di applicare modifiche.

downloads-tui-inspect-the-pending-action-s-result-first = Esamina prima il risultato dell'azione in sospeso.

downloads-tui-pause-the-job-to-edit-it-mirrors = Metti in pausa l'attività per modificarla. I mirror richiedono un riferimento SHA-256 fornito.

downloads-tui-cancellation-is-unavailable-in-this-state = L'annullamento non è disponibile in questo stato.

downloads-tui-pause-or-stop-the-job-before-changing = Metti in pausa o arresta l'attività prima di modificarne il collegamento.

downloads-tui-no-candidate-checkpoint-r-can-restart-from = Nessun punto salvato disponibile. R può riavviare da zero quando lo stato lo consente.

downloads-tui-action-unavailable-in-this-state-wait-for = Azione non disponibile in questo stato. Attendi la conferma o esamina i dettagli.

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    Ridimensiona ad almeno 40×14.
    q: chiudi client

downloads-tui-filter-queues = Filtra code

downloads-tui-apply-options = Applica opzioni

downloads-tui-queue-and-options = Coda e opzioni

downloads-tui-add-download-2 = Aggiungi download

downloads-tui-help = Aiuto

downloads-tui-connected = Connesso

downloads-tui-connecting = Connessione in corso...

downloads-tui-cancel-this-download = Annullare questo download?

downloads-tui-the-transfer-will-stop-the-partial-file = Il trasferimento si interromperà. Il file parziale verrà conservato.

downloads-tui-c-confirm-cancellation-esc-back = c  Conferma annullamento     Esc  Indietro

downloads-tui-restart-from-zero = Riavviare da zero?

downloads-tui-the-previous-partial-file-is-kept = Il file parziale precedente verrà conservato.

downloads-tui-r-confirm-restart-esc-back = R Conferma riavvio  Esc Indietro

downloads-tui-downloads-will-continue-in-the-daemon = I trasferimenti continueranno.

downloads-tui-q-enter-close-client-esc-back = q / Invio  Chiudi client     Esc  Indietro

downloads-tui-f7-automations-weekly-schedule = F7          Automazioni: pianificazione settimanale

downloads-tui-f6-manual-profile-control-in-downloads = F6          Controllo manuale del profilo in Download

downloads-tui-a-add-an-http-https-download = a           Aggiungi download HTTP/HTTPS

downloads-tui-settings-keeps-the-current-form = ,           Impostazioni · Mantiene il modulo attuale

downloads-tui-literal-name-uuid-search-enter-applies = /           Cerca nome/UUID letterale · Invio applica

downloads-tui-t-state-f-queue-newer-older-f5 = t Stato f Coda [ Più recenti ] Meno recenti F5 Prima pagina

downloads-tui-up-down-select-pageup-pagedown-scroll = Su/Giù      Seleziona · PageUp/PageDown scorrono la pagina

downloads-tui-enter-inspect-selection = Invio       Esamina selezione

downloads-tui-c-cancel-selection-with-confirmation = c           Annulla selezione (con conferma)

downloads-tui-s-start-a-job-saved-in-queue = s           Avvia attività salvata in coda

downloads-tui-p-pause-and-save-pending-writes = p           Metti in pausa e salva le scritture in sospeso

downloads-tui-r-resume-after-revalidation = r           Riprendi dopo la riconvalida

downloads-tui-r-restart-from-zero-confirm = R           Riavvia da zero (con conferma)

downloads-tui-u-change-link-and-restart-confirm = u           Cambia collegamento e riavvia (con conferma)

downloads-tui-o-m-policy-mirrors = o / m       Regole / mirror

downloads-tui-g-shared-profile-limits = g           Limiti condivisi del profilo

downloads-tui-tab-next-field-in-the-form = Tab         Campo successivo del modulo

downloads-tui-ctrl-u-clear-the-field-being-edited = Ctrl+U      Svuota il campo in modifica

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Ctrl+C  Disconnetti senza interrompere le attività

downloads-tui-esc-enter-back = Esc / Invio Indietro

downloads-tui-selected-uuid-outside-page-enter-inspects = L'UUID selezionato è fuori pagina. Invio esamina il record.

downloads-tui-f5-inspect-this-uuid = F5 Esamina questo UUID

downloads-tui-awaiting-acknowledgement-durable-barrier = In attesa della conferma di ricezione/persistenza delle scritture

downloads-tui-q-ctrl-c-close-client = q / Ctrl+C Chiudi client

downloads-tui-n-prepare-new-download-esc-keep-receipt = n Prepara nuovo download
    Esc Mantieni ricevuta e torna indietro

downloads-tui-search-type-enter-apply-esc-finish-editing = Ricerca: digita  Invio: applica  Esc: termina modifica

downloads-tui-r-confirm-restart-esc-enter-back = R: conferma riavvio  Esc/Invio: indietro

downloads-tui-c-confirm-cancellation-esc-enter-back = c: conferma annullamento  Esc/Invio: indietro

downloads-tui-q-enter-close-client-esc-back-2 = q/Invio: chiudi client  Esc: indietro

downloads-tui-esc-enter-back-2 = Esc/Invio: indietro

downloads-tui-f5-refresh-h-library-esc-back-q = F5 Aggiorna h Libreria Backspace/Esc Indietro q Esci

downloads-tui-f6-profile-a-add-l-links-b = F6 Profilo a Aggiungi l Collegamenti b Code
    h Libreria , Impostazioni / Cerca g ? q

downloads-tui-schedule-review-disable-f7-blocked = Pianificazione: controlla/disattiva F7 | bloccato

downloads-tui-profile-status-pending-f6 = Stato del profilo in attesa | F6

downloads-tui-profile-pausing-f6-barriers = Profilo in fase di pausa | F6 | attesa scritture

downloads-tui-profile-paused-f6-queue-waiting = Profilo in pausa | F6 | coda in attesa

downloads-tui-all = Tutti

downloads-tui-unavailable = Non disponibile

downloads-tui-loading = Caricamento

downloads-tui-error = Errore

downloads-tui-changed-f5 = Modificato: F5

downloads-tui-draft-search-enter-applies = Ricerca in modifica: Invio applica

downloads-tui-reading-the-daemon-catalog = Caricamento dei download…

downloads-tui-f5-retries-no-resident-jobs-does-not = Premi F5 per aggiornare.

downloads-tui-no-rows-in-this-scope = Nessuna riga in questa selezione.

downloads-tui-review-search-state-queue-or-press-f5 = Controlla ricerca, stato e coda oppure premi F5 per la prima pagina.

downloads-tui-your-next-download-starts-here = Il tuo prossimo download inizia qui.

downloads-tui-press-a-to-enter-a-url-and = Premi a per inserire un URL e il file di destinazione.

downloads-tui-the-same-queue-is-available-on-the = La stessa coda è disponibile sul desktop.

downloads-tui-record-retired-f5-refreshes = Record ritirato dalla cronologia · F5 aggiorna

downloads-tui-wait-review-schedule = In attesa: controlla la pianificazione

downloads-tui-wait-profile-pause = In attesa: profilo in pausa

downloads-tui-name = Nome

downloads-tui-state-received = Stato / ricevuti

downloads-tui-state = Stato

downloads-tui-received-total = Ricevuti / totale

downloads-tui-record-retired = Record rimosso

downloads-tui-it-contains-no-executable-job-or-file = Non contiene attività eseguibili né percorsi di file.

downloads-tui-h-library-f5-inspect-receipt-esc-back = h Libreria  F5 Esamina ricevuta  Backspace/Esc Indietro

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5 esamina di nuovo lo stesso UUID. Esc mantiene la selezione e torna indietro.

downloads-tui-unknown = sconosciuto

downloads-tui-saving-pending-writes-before-confirming-the-pause = Salvataggio delle scritture in sospeso prima di confermare la pausa.

downloads-tui-calculated-sha-256 = SHA-256 calcolato:

downloads-tui-supplied-reference-sha-256 = SHA-256 di riferimento fornito:

downloads-tui-a-match-does-not-establish-authenticity = La corrispondenza non dimostra l'autenticità.

downloads-tui-local-fingerprint-without-reference-comparison = Impronta locale, senza confronto con un riferimento.

downloads-tui-public-diagnostic-abbreviated-private-record-retained = Diagnostica pubblica abbreviata. Il registro privato è conservato.

downloads-tui-esc-back = Backspace/Esc: indietro

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = In fase di ripristino: { $count }

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = Ricevuti: { $received } B · Salvati in modo durevole: { $durable } B

downloads-tui-filter-all = Tutti

downloads-tui-page-newer = Più recenti

downloads-tui-page-older = Meno recenti

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t Stato f Coda [ { $newer } ] { $older } F5

downloads-tui-size-unknown = sconosciuto

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = Personalizzato

downloads-tui-origin-global = Valore globale ereditato

downloads-tui-origin-global-revision = Globale r{ $revision }

downloads-tui-origin-profile = Profilo { $id } r{ $revision }

downloads-tui-origin-batch = Lotto { $id } r{ $revision }

downloads-tui-origin-queue = Coda ereditata { $id } r{ $revision }

downloads-tui-origin-mixed = Origine di ciascun campo

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = Caricamento del record…

downloads-tui-record-unavailable = Record non disponibile in questa vista.

downloads-tui-loading-record-revision = Caricamento della revisione del record…

downloads-tui-record-observation = Ultima revisione rilevata del record

downloads-tui-metrics = { $rate } | { $streams ->
        [one] { $streams } flusso
       *[other] { $streams } flussi
    } | Tempo rimanente { $eta }

downloads-tui-job-id = ID: { $id }

downloads-tui-detail-destination = Destinazione: { $value }

downloads-tui-detail-source = Origine: { $value }

downloads-tui-detail-received = Ricevuti: { $value }

downloads-tui-detail-durable = Byte salvati in modo durevole: { $bytes }

downloads-tui-detail-generation = Generazione: { $generation }

downloads-tui-priority-low = Bassa

downloads-tui-priority-normal = Normale

downloads-tui-priority-high = Alta

downloads-tui-detail-queue = Coda e priorità: { $id } / { $priority }

downloads-tui-detail-policy-origin = Regole applicate: { $origin }

downloads-tui-detail-directory-origin = Cartella applicata: { $origin }

downloads-tui-origin-mode = Modalità: { $origin }

downloads-tui-origin-streams = Flussi: { $origin }

downloads-tui-origin-rate = Velocità: { $origin }

downloads-tui-detail-verification = Verifica: { $value }

downloads-tui-public-technical-message = Dettaglio tecnico pubblico: { $value }

downloads-tui-public-technical-action = Azione tecnica pubblica: { $value }

downloads-tui-detail-transfer-policy = Modalità: { $mode } · Limite: { $ceiling }

downloads-tui-rate-unlimited = senza limite per l'attività (restano attivi i limiti condivisi)

downloads-tui-detail-rate-cap = Limite di velocità dell'attività: { $rate }

downloads-tui-detail-mirrors = Mirror (riavvio da zero, richiedono SHA-256): { $value }

downloads-gui-all-queues = Tutte le code

downloads-gui-alternatives = Alternative…

downloads-gui-applied-policy = Criterio applicato

downloads-gui-back = Indietro

downloads-gui-cancel-confirm = Conferma annullamento

downloads-gui-cancel-confirm-label = Conferma annullamento del download

downloads-gui-cancel-download = Annulla download

downloads-gui-catalog-draft = Premi Invio nel campo di ricerca per applicare le modifiche.

downloads-gui-catalog-pending = Aggiornamento dei download…

downloads-gui-catalog-stale = Il catalogo è cambiato. Aggiorna dalla prima pagina. La ricerca e i dettagli vengono mantenuti.

downloads-gui-change-link = Cambia collegamento…

downloads-gui-concurrency-label = Scelta del numero di flussi

downloads-gui-connected = Connesso

downloads-gui-connected-stale = Connesso · Stato non aggiornato

downloads-gui-connecting = Connessione in corso…

downloads-gui-control-barrier = In attesa della persistenza delle scritture. Lo stato finale non è ancora confermato.

downloads-gui-control-indeterminate = Risultato indeterminato. Esamina lo stato attuale prima di riprovare.

downloads-gui-control-reconciled = Stato attuale esaminato. La richiesta originale rimane senza conferma.

downloads-gui-destination = Destinazione

downloads-gui-destination-origin = Origine della destinazione

downloads-gui-detail-elsewhere = Il record selezionato è fuori da questa pagina. Cambiare pagina non lo annulla né lo ritira.

downloads-gui-diagnostic-abbreviated = Diagnostica pubblica abbreviata. Il registro privato è conservato.

downloads-gui-durable-label = Salvato in modo durevole su disco

downloads-gui-empty-help = Modifica il filtro o la ricerca e aggiorna oppure aggiungi un collegamento qui sopra.

downloads-gui-empty-title = Nessun download in questi risultati

downloads-gui-eta-label = Tempo residuo stimato

downloads-gui-eta-unavailable = Nessuna stima affidabile

downloads-gui-expected-sha256 = Riferimento SHA-256 fornito

downloads-gui-field-options = Opzioni effettive per campo…

downloads-gui-filter-by-queue = Filtra i download per coda

downloads-gui-filter-by-state = Filtra i download per stato

downloads-gui-inspect-by-id = Dettagli per UUID

downloads-gui-inspected-id = UUID esaminato

downloads-gui-inspection-not-observed = Questo UUID non compare nella rilevazione di controllo. Aggiorna per esaminare il record. La sua assenza non ne dimostra il ritiro.

downloads-gui-inspection-unconfirmed = Dettagli non confermati

downloads-gui-list-keyboard = Usa i tasti freccia per spostarti tra le righe. Spazio contrassegna o deseleziona un download. Puoi anche usare il pulsante Contrassegna di ogni riga e scegliere un'azione per esaminarla. Invio apre il riepilogo. S avvia un'attività salvata, P la mette in pausa, R la riprende e Maiusc+R apre l'opzione di riavvio.

downloads-gui-loading-help = Lettura della coda e della cronologia di questo profilo.

downloads-gui-loading-title = Caricamento dei download

downloads-gui-local-sha256 = Impronta SHA-256 locale

downloads-gui-lookup-label = Ricerca di un record

downloads-gui-lookup-pending = Lettura dell'UUID selezionato. I dettagli precedenti vengono mantenuti fino alla risposta.

downloads-gui-mirrors-empty = Nessuna alternativa configurata

downloads-gui-mirrors-label = Origini alternative

downloads-gui-newer = Più recenti

downloads-gui-older = Meno recenti

downloads-gui-operation-busy = Attendi la conferma dell'operazione attuale prima di inviarne un'altra.

downloads-gui-options = Opzioni…

downloads-gui-origin = Origine

downloads-gui-overview = Panoramica

downloads-gui-overview-accessible = Riepilogo del download

downloads-gui-pausing = Sospensione in corso…

downloads-gui-payload-cap-label = Limite di velocità dei dati del file

downloads-gui-payload-unlimited = Nessun limite per attività

downloads-gui-queue-options = Coda e priorità…

downloads-gui-queue-priority-label = Coda / priorità

downloads-gui-queue-unavailable = Coda non disponibile

downloads-gui-received = Ricevuti

downloads-gui-recovery-cancelled = Il download è stato annullato. Riavviare da zero conserva il file temporaneo precedente.

downloads-gui-recovery-held = Salvato in coda. Il download inizierà solo quando sceglierai Avvia. Puoi modificarne le opzioni o annullarlo.

downloads-gui-recovery-mismatch = L'impronta non corrisponde al riferimento. Il file temporaneo è stato conservato e non è stato pubblicato. Controlla il riferimento prima di scaricare di nuovo.

downloads-gui-recovery-pausing = Salvataggio delle scritture in sospeso prima della pausa.

downloads-gui-recovery-resumable = I dati salvati potrebbero essere riutilizzabili. Riprendi verificherà nuovamente il file e il server prima di continuare.

downloads-gui-recovery-unavailable = Nessun punto di ripresa valido disponibile. Puoi ricominciare da zero e conservare il file temporaneo precedente.

downloads-gui-refresh = Aggiorna

downloads-gui-refresh-first = Aggiorna prima pagina

downloads-gui-resources = Risorse

downloads-gui-resources-accessible = Limiti del profilo e utilizzo logico dello spazio

downloads-gui-restart = Ricomincia da zero…

downloads-gui-restart-confirm = Conferma riavvio

downloads-gui-restart-confirm-label = Conferma riavvio da zero

downloads-gui-retired-label = Record rimosso

downloads-gui-retired-record = Record rimosso

downloads-gui-retry-stale = L'attività è cambiata o si è disconnessa. Controlla lo stato prima di riavviare.

downloads-gui-search = Cerca

downloads-gui-search-accessible = Cerca download per nome o UUID · Invio applica

downloads-gui-sections = Sezioni

downloads-gui-settings-shortcut = Impostazioni, Ctrl+virgola

downloads-gui-status = Stato

downloads-gui-record-inspected = Record esaminato · Revisione { $revision }

downloads-gui-streams-label = Flussi attivi / limite

downloads-gui-switch-language = Cambia lingua

downloads-gui-throughput-label = Velocità utile

downloads-gui-transfer-mode = Modalità di trasferimento

downloads-gui-unread-help = Verifica la connessione al servizio locale e aggiorna l’elenco.

downloads-gui-unread-title = Download non disponibili

downloads-gui-verification-label = Confronto

downloads-gui-your-downloads = I tuoi download

downloads-gui-inspect-current = Esamina lo stato attuale

downloads-gui-job-operation = Operazione sull'attività

downloads-gui-keyboard-help = Ctrl+N aggiungi · Ctrl+F cerca · ↑↓ seleziona · Invio dettagli · Ctrl+PageUp/PageDown più recenti/meno recenti · Ctrl+R prima pagina · S avvia · P pausa · R riprendi. Alla chiusura i download continuano.

downloads-gui-pending-configuration = In attesa della conferma delle impostazioni. I campi modificati vengono mantenuti.

downloads-gui-pending-links = In attesa della conferma del lotto di Collegamenti. Le sue voci e questa bozza di download vengono mantenute.

downloads-gui-pending-resources = In attesa della conferma delle risorse. I campi modificati vengono mantenuti.

downloads-gui-reconnect = Riconnetti

downloads-gui-reconnected-catalog = Connessione ristabilita. Aggiorna il catalogo. La pagina e la ricerca vengono mantenute.

downloads-gui-reconnected-detail = Connessione ristabilita. Esamina di nuovo questo UUID. L'ultimo stato conosciuto viene mantenuto.

downloads-gui-actions-aria = Azioni: { $name }

downloads-gui-cancel-description = Annulla: { $name }. Il download verrà interrotto. Il file parziale e i file completati verranno conservati.

downloads-gui-close = Chiudi

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · Record ritirato dalla cronologia r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = Tutti

downloads-gui-filter-state = Stato: { $state }

downloads-gui-inspection-error = { $detail } Aggiorna questo record per riprovare senza avviare un download.

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = Lotto { $id } r{ $revision }

downloads-gui-origin-custom = Personalizzato

downloads-gui-origin-global = Valore globale ereditato

downloads-gui-origin-global-revision = Globale r{ $revision }

downloads-gui-origin-mixed = Origine di ciascun campo

downloads-gui-origin-profile = Profilo { $id } r{ $revision }

downloads-gui-origin-queue = Ereditato dalla coda { $id } r{ $revision }

downloads-gui-payload-cap = { $rate } byte/s

downloads-gui-policy-origins = Modalità: { $mode } · Flussi: { $streams } · Velocità: { $rate }

downloads-gui-priority-high = Alta

downloads-gui-priority-low = Bassa

downloads-gui-priority-normal = Normale

downloads-gui-problem-technical = Estratto non tradotto della diagnostica originale: { $message } · Azione originale: { $action }

downloads-gui-profile-summary = Profilo: { $profile } · Attive: { $active }

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received } / sconosciuto

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = Ripristino delle attività in sospeso: { $pending }. Attendi il ripristino prima di modificare un download.

downloads-gui-retired-detail = Record ritirato dalla cronologia · { $id } · r{ $previous } → r{ $revision } · ricevuta { $sequence }. La ricevuta si aprirà nella libreria al termine dell'azione in sospeso. Non è presente un'attività eseguibile.

downloads-gui-retry-description = Riavvia: { $name }. Il download ricomincerà da zero. Il file temporaneo precedente verrà conservato separatamente. Ricevuti: { $received } · Salvati in modo durevole su disco: { $durable }.

downloads-gui-row-retired = Record { $id } ritirato dalla cronologia. Esamina la ricevuta o aggiorna il catalogo.

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = Risultati: { $filter }

downloads-gui-scope-queue = Risultati: { $filter } · Coda { $queue }

downloads-gui-scope-queue-search = Risultati: { $filter } · Coda { $queue } · Ricerca: { $search }

downloads-gui-scope-search = Risultati: { $filter } · Ricerca: { $search }

downloads-gui-search-placeholder = Cerca per nome o UUID

downloads-gui-shown = Visualizzati: { $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }

downloads-units-size = { $amount } { $unit }

downloads-units-rate = { $amount } { $unit }/s

downloads-units-seconds = { $seconds } s

downloads-units-minutes = { $minutes } min { $seconds } s

downloads-units-hours = { $hours } h { $minutes } min { $seconds } s

downloads-gui-keyboard-settings = Tab passa tra Trasferimento, Profili, Risorse e Integrazione con il browser · Ctrl+virgola apre Impostazioni.

downloads-gui-keyboard-library = Ctrl+F cerca · ↑↓ selezionano · Invio esamina · Esc torna indietro. Aprire e individuare sono azioni esplicite. Il ritiro di un record conserva i file.

downloads-gui-keyboard-schedule = Tab passa tra giorni, orari, fuso e azioni · Ctrl+Invio salva senza attivare · Ctrl+Maiusc+P richiede l'anteprima · F5 aggiorna stato e revisione conservando i campi · Esc torna indietro e mantiene la bozza. La disattivazione non riprende i download.

downloads-gui-keyboard-queues = Ctrl+Maiusc+Q Code · Tab passa fra i controlli · Esc torna indietro. La priorità distribuisce le ammissioni senza modificare la larghezza di banda. Alla chiusura il demone continua a funzionare.

downloads-gui-keyboard-links = Ctrl+Maiusc+N Collegamenti · Ctrl+O importa file · Ctrl+Invio esamina · ↑↓ scegli riga · Spazio includi · Invio modifica · Esc indietro. Importare e incollare non avvia download.

downloads-gui-compact-exact = { $compact } ({ $exact })

downloads-cli-wait-detached = Client disconnesso. Il demone mantiene l'attività.

downloads-cli-wait-timeout = Tempo di attesa scaduto. Il demone mantiene l'attività.

completion-cli-about = Scrivi uno script di completamento sullo standard output. La generazione non installa lo script né avvia il demone.

completion-cli-shell = Shell che caricherà lo script.

completion-cli-script-only = I completamenti sono script di shell. Ometti --json per generarne uno.

completion-cli-write-failed = Impossibile scrivere lo script di completamento

completion-cli-no-directory-match = Nessuna cartella corrispondente

downloads-help-root = Liquid — download gestiti da un demone locale

downloads-help-exits = Uscire dalla TUI o interrompere --wait disconnette il client e mantiene l'attività. Codici di uscita: 0 successo, 1 errore, 2 argomenti, 3 intervento, 4 demone/protocollo, 5 tempo scaduto.

downloads-help-url = URL di origine HTTP/HTTPS.

downloads-help-output = Percorso del file di destinazione. I file esistenti non vengono mai sovrascritti.

downloads-help-queue = UUID della coda. I campi omessi ne ereditano i valori.

downloads-help-queue-revision = Revisione della coda alla prima ammissione. Se omessa, viene letta per riconciliare i tentativi successivi.

downloads-help-filename = Nome del file nella cartella ereditata. Non indicare un percorso.

downloads-help-sha = SHA-256 di riferimento: 64 cifre esadecimali. La pubblicazione richiede una corrispondenza.

downloads-help-hold = Salva senza avviare. Esegui liquid start UUID per iniziare il download.

downloads-help-wait = Attendi il risultato. Una pausa termina l'attesa con il codice 3. Ctrl+C disconnette soltanto.

downloads-help-timeout = Secondi per --wait: da 1 a 31536000. Il download continua allo scadere del tempo.

downloads-help-inherit-mode = Eredita la modalità di trasferimento.

downloads-help-inherit-streams = Eredita il limite dei flussi.

downloads-help-inherit-rate = Eredita il limite di velocità. --rate 0 rimuove il limite proprio dell'attività.

downloads-help-filter-scope = Filtra l'elenco senza modificare le attività.

downloads-help-filter-missing = Non disponibile: { $id }

downloads-error-rate-scope-capacity = I limiti di velocità sono in uso o il loro credito si sta ancora ripristinando. Attendi e controlla il lavoro prima di riprovare. Codice: { $code }.

downloads-error-rate-scope-in-use = Un altro trasferimento dello stesso lavoro sta ancora usando il limite di velocità. Attendi che termini e aggiorna lo stato. Codice: { $code }.

downloads-reason-queue-wait = Un flusso è in attesa a causa del limite di velocità della coda.

downloads-reason-budget-wait = Un flusso attende capacità di trasferimento locale.

downloads-cli-signal-unavailable = Impossibile ricevere il segnale di interruzione. Il demone continua a funzionare.

downloads-selection-mark = Contrassegna

downloads-selection-marked-row = Contrassegnato · { $row }

downloads-selection-unmark = Deseleziona

downloads-selection-review = Esamina selezione

downloads-selection-apply = Applica

downloads-selection-clear = Cancella selezione

downloads-selection-back = Indietro senza inviare

downloads-selection-close = Chiudi

downloads-selection-notice = Sono interessate solo le revisioni elencate. Ogni download ha un proprio risultato. Una pausa accettata può essere ancora in attesa delle scritture su disco.

downloads-selection-waiting = In attesa della ricevuta del demone.

downloads-selection-unconfirmed = Risultato non confermato. Esamina ogni UUID contrassegnato prima di decidere come procedere. Svuotare questa vista non annulla né ripete il comando.

downloads-selection-result-title = Risultati della selezione

downloads-selection-operation = { $action } · Richiesta { $request }

downloads-selection-scope = { $count ->
    [one] 1 download selezionato
   *[other] { $count } download selezionati
    }

downloads-selection-target = { $id } · revisione { $revision }

downloads-selection-accepted = { $target } · Accettato: { $state }, revisione { $revision }

downloads-selection-invalid = [{ $code }] Seleziona da 1 a 32 UUID distinti, ciascuno con la propria revisione positiva rilevata.

downloads-selection-full = [{ $code }] Tutti i 32 posti sono occupati. Deseleziona un download prima di contrassegnarne un altro.

downloads-selection-duplicate = [{ $code }] Un UUID appare due volte. Includi ogni UUID una sola volta.

downloads-selection-uncertain-error = [{ $code }] Risultato non confermato. Esamina questo UUID prima di decidere un'altra azione.

downloads-selection-not-attempted = [{ $code }] Non è stata eseguita alcuna azione su questo download perché un risultato precedente non è stato confermato.

downloads-selection-tui-hint = Spazio Contrassegna   M Esamina

downloads-selection-tui-review-keys = Sinistra/Destra Azione   Su/Giù Scorri   Invio Esamina   X Cancella   Esc Indietro

downloads-selection-tui-confirm-keys = Y Applica   Esc Indietro

downloads-selection-tui-read-keys = Su/Giù Scorri   X Cancella   Esc Indietro

downloads-selection-tui-pending-keys = Su/Giù Scorri   Esc Indietro

downloads-selection-tui-offline = Aggiorna la connessione e attendi il ripristino del profilo prima di inviare.

downloads-selection-tui-empty = Nessun download contrassegnato. Torna indietro e premi Spazio su ciascuna riga da contrassegnare.

downloads-selection-cli-help = Esamina un comando di controllo per revisioni specifiche delle attività. Non viene inviato nulla senza --apply.

downloads-selection-cli-targets = Da 1 a 32 voci UUID@REV distinte nell'ordine di elaborazione.

downloads-selection-cli-apply = Invia una sola volta le esatte revisioni esaminate. Le singole righe possono non riuscire.

downloads-selection-cli-preview = Verifica locale. Per inviare, ripeti esattamente questi argomenti con --apply.

downloads-gui-start-title = Il tuo primo download

downloads-gui-start-caption = Trascina qui un link o incolla un URL per iniziare.

downloads-gui-paste = Incolla link

downloads-gui-keys = Scorciatoie da tastiera

downloads-gui-active = Attivi

downloads-gui-activity = Attività

downloads-gui-files = File

downloads-gui-origins = Fonti

downloads-gui-job-options = Opzioni

downloads-gui-all-actions = Cerca azioni

downloads-gui-clear-search = Cancella filtri

downloads-gui-global-speed = Velocità totale

downloads-gui-protocols = Altri protocolli

downloads-gui-close-notice = I trasferimenti continuano dopo la chiusura di questa finestra.
