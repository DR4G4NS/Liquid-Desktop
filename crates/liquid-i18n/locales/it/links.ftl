## Links. Missing translations use the English catalog.

links-common-conflict = Il gruppo è cambiato. Aggiorna la revisione, conserva la bozza e conferma di nuovo. ({ $code })

links-common-invalid-batch = Controlla nome, cartella ed elenco. Il limite è di 64 KiB e 128 righe non vuote. ({ $code })

links-common-invalid-url = Usa un collegamento HTTP o HTTPS diretto senza credenziali nell’URL. Controlla la riga prima di accettarla. ({ $code })

links-common-invalid-edit = Impossibile applicare la modifica. Aggiorna il gruppo e controlla le righe in attesa. ({ $code })

links-common-unavailable = Il gruppo non è più disponibile. Aggiorna l’elenco. I lavori accettati sono stati conservati. ({ $code })

links-common-capacity = È stato raggiunto il limite di gruppi o di richieste conservate. Controlla i gruppi salvati prima di crearne un altro. ({ $code })

links-common-entry-accepted = Questa riga ha già un lavoro accettato. Aprilo per gestirlo. L’acquisizione originale viene conservata. ({ $code })

links-common-empty-selection = Seleziona almeno una riga in attesa prima di accettare il gruppo. ({ $code })

links-common-destination-conflict = Più voci usano la stessa destinazione. Rinomina o deseleziona una voce. I file esistenti vengono conservati. ({ $code })

links-common-reference = Impossibile individuare il riferimento accettato. Aggiorna il gruppo senza creare un lavoro sostitutivo. ({ $code })

links-common-queue-unavailable = La coda non è più disponibile. Scegline un’altra e controlla le opzioni prima di applicarle. ({ $code })

links-common-input-selection = Seleziona da 1 a 8 file di testo UTF-8.

links-common-input-path = Seleziona un file con un percorso più breve (massimo 4096 byte).

links-common-input-regular = Seleziona un file normale. Non si possono importare cartelle, collegamenti simbolici, dispositivi o pipe.

links-common-input-size = I dati superano 64 KiB. Dividi il file o la selezione.

links-common-input-utf8 = Salva l’elenco come testo UTF-8. È consentito un BOM iniziale.

links-common-input-controls = Inserisci un collegamento per riga. Gli unici caratteri di controllo ammessi sono CR e LF.

links-common-input-lines = I dati superano 128 righe non vuote. Suddividi l’elenco.

links-common-input-empty = Nessuna riga contiene un collegamento. Scegli un altro elenco.

links-common-input-read = Impossibile leggere integralmente i dati senza che cambino. Controlla l’accesso e riprova.

links-common-input-cancelled = Importazione annullata.

links-common-input-busy = Un’importazione è ancora in corso. Attendi che termini prima di avviarne un’altra.

links-common-input-file = File { $index }: { $message }

links-common-status-accepted = Salvato in coda

links-common-status-started = Avvio accettato

links-common-status-already-accepted = Già accettato

links-common-status-rejected = Rifiutato

links-common-duplicate-url = Stesso URL inserito, carattere per carattere

links-common-duplicate-destination = Stessa destinazione

links-common-duplicate-entry = riga { $id }

links-common-duplicate-job = lavoro { $id }

links-common-duplicate = { $kind }: { $target }

links-common-public-diagnostic = { $guidance }
    Messaggio pubblico: { $message }
    Azione di ripristino: { $action }
    { $notice }

links-common-diagnostic-abbreviated = Diagnostica pubblica abbreviata. Il registro privato è conservato.

links-cli-input = { $message } ({ $code })

links-cli-queue-required = Specifica --queue per personalizzare le opzioni del gruppo.

links-cli-invalid-directory = Cartella non valida.

links-cli-directory-choice = Specifica --directory o --inherit-directory.

links-cli-directory-required = Specifica --directory.

links-cli-input-worker = Impossibile leggere i dati entro il limite. Controlla l’accesso e riprova.

links-cli-edit-required = Specifica --output o --url.

links-cli-list-empty = Nessun gruppo. Usa links create o apri Collegamenti nella TUI.

links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }

links-cli-batch = { $id }  r{ $revision }  { $name }

links-cli-snapshot = Stato del gruppo: { $queue } r{ $revision } / { $mode } / { $streams } / { $origin }

links-cli-directory = Cartella: { $path }

links-cli-retired = Accettazione ritirata: { $id } r{ $revision }. L’acquisizione originale è conservata. Non c’è un lavoro attuale.

links-cli-pending-options-only = La configurazione attuale del gruppo descrive solo le voci in attesa. Non permette di ricavare le opzioni precedenti di un lavoro.

links-cli-pending-queue = Coda applicata alla riga in attesa: { $queue } / { $priority }

links-cli-origins = Criterio: { $policy }. Cartella: { $directory }

links-cli-entry = { $id } [{ $selected }] { $name }  { $source }

links-cli-size-unknown = Dimensione sconosciuta

links-cli-size = Dimensione rilevata in byte: { $bytes }

links-cli-job = Lavoro accettato: { $id }

links-cli-current = Lavoro attuale: { $id } r{ $revision } / { $state }

links-cli-current-options = Opzioni attuali: { $mode } / { $streams } / { $rate }

links-cli-current-queue = Coda attuale: { $queue } / { $priority }

links-cli-current-unavailable = Le opzioni attuali non sono disponibili. L’acquisizione originale non permette di determinarle.

links-cli-result = Riga { $id }: { $status }

links-cli-removed = Gruppo rimosso. Lavori e file conservati: { $id }

links-cli-capture-path = Destinazione dell’acquisizione originale: { $path }

links-cli-current-path = Destinazione attuale: { $path }

links-cli-pending-path = Destinazione della riga in attesa: { $path }

links-gui-one-link-per-line-pasting-does-not-start-downloads = Un collegamento per riga. Incollare i collegamenti non avvia i download.

links-gui-package-name = Nome del gruppo

links-gui-existing-destination-directory = Cartella di destinazione esistente

links-gui-utf-8-file-path = Percorso del file UTF-8

links-gui-leave-empty-to-keep-the-private-link = Lascia vuoto per mantenere il collegamento privato

links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = Il gruppo accetta fino a 64 KiB di testo senza caratteri NUL. Riduci i dati inseriti.

links-gui-batch-prepared-for-review-no-downloads-have-been-started = Gruppo pronto per il controllo. Nessun download avviato.

links-gui-review-changes-saved = Modifiche del controllo salvate.

links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = Opzioni delle voci in attesa salvate. I lavori accettati conservano la propria configurazione.

links-gui-batch-restored-from-the-daemon = Gruppo ripristinato dal demone.

links-gui-batch-removed-jobs-and-files-are-kept = Gruppo rimosso. Lavori e file conservati.

links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = Il demone non ha restituito il controllo previsto. Ricarica il gruppo.

links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = Attendi l’operazione in corso oppure salva o scarta la modifica prima di importare. L’acquisizione è conservata.

links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = Seleziona fino a 8 file di collegamenti UTF-8. Nessun file è stato caricato.

links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = Lettura dei file in background. L’importazione prepara il testo. Il controllo salva il gruppo.

links-gui-enter-a-utf-8-file-path-with-one-link-per-line = Inserisci il percorso di un elenco di collegamenti UTF-8 o di un file Metalink 4.

links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = Conferma o annulla le opzioni del gruppo prima di importare. L’acquisizione è conservata.

links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = Salva o scarta la modifica della voce prima di importare. L’acquisizione è conservata.

links-gui-import-utf-8-link-files = Importa file di collegamenti UTF-8

links-gui-could-not-open-the-picker-use-enter-path-to-load-a = Impossibile aprire il selettore. Usa «Inserisci percorso» per caricare un file.

links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = Importazione annullata. Puoi modificare l’acquisizione. Se il sistema sta terminando la lettura, attendi prima di importare di nuovo.

links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = L’acquisizione è cambiata durante la lettura. La modifica è conservata. Importa di nuovo per controllarla.

links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = Termina la richiesta oppure salva o scarta la modifica prima di incollare un altro gruppo. L’acquisizione precedente è conservata.

links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = L’acquisizione esistente usa una coda, un criterio o impostazioni ereditate diversi ed è stata conservata. Il testo in arrivo non è stato salvato. Controlla l’acquisizione o cancella il testo e copia e incolla di nuovo i collegamenti con le opzioni di aggiunta.

links-gui-paste-prepared-for-review-the-single-download-form-is-kept = Testo incollato pronto per il controllo. Il modulo per il singolo download è conservato.

links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = L’acquisizione combinata supera 64 KiB. I dati precedenti sono conservati. Riduci o sostituisci il testo in Collegamenti.

links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = La voce contiene modifiche non salvate. Salvale o scartale prima di uscire.

links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = Inserisci i collegamenti, il nome del gruppo e una cartella esistente. Il testo può occupare fino a 64 KiB.

links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = Non ci sono più voci in attesa oppure è cambiata l’identità del gruppo. La selezione modificata è conservata. Nessuna modifica applicata.

links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = Selezione locale conservata. Il controllo fisserà i valori nel demone. Nessun download avviato.

links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = Il gruppo è cambiato durante la selezione. Riaprilo e controllalo di nuovo. Nessuna opzione applicata.

links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = Scegli Generale o un’altra coda da riconfigurare. Il controllo precedente è conservato.

links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = La conferma non corrisponde più al gruppo o non ci sono voci in attesa. Ripeti il controllo.

links-gui-save-or-discard-the-edit-before-changing-entries = Salva o scarta la modifica prima di cambiare voce.

links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = Inserisci un nome file senza separatori e una cartella esistente. Il demone controllerà la destinazione.

links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = Salva o scarta la modifica della voce prima di accettare il gruppo.

links-gui-save-or-discard-the-edit-before-removing-the-batch = Salva o scarta la modifica prima di rimuovere il gruppo.

links-gui-custom-policy-for-pending-entries = Criterio personalizzato per le voci in attesa

links-gui-stream-ceiling-1-64 = Numero massimo di flussi (1–64)

links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = Velocità in byte/s (vuoto o 0 per non impostare un limite proprio)

links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = Il criterio personalizzato è incompleto o non valido. Correggi i campi prima di confermare.

links-gui-custom-policy = Criterio personalizzato

links-gui-confirm-pending-entry-options = Conferma le opzioni delle voci in attesa

links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = Un altro client ha modificato il gruppo. Mantieni le opzioni precedenti, ricarica il controllo e scegli di nuovo. Questa conferma non verrà applicata.

links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = Le cartelle di TUTTE le voci in attesa verranno SOSTITUITE, comprese quelle personalizzate. I nomi dei file vengono mantenuti. Le voci accettate e i relativi file restano invariati.

links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = La destinazione e la sua origine vengono conservate per OGNI riga. Cambiano solo la coda, la priorità e il criterio delle voci in attesa.

links-gui-no-directory-choose-again = Nessuna cartella. Scegli di nuovo.

links-gui-keep-previous-options = Mantieni le opzioni precedenti

links-gui-refresh-revision-preview-keep-fields = Aggiorna la revisione e l’anteprima mantenendo i campi

links-gui-import-files = Importa file…

links-gui-enter-path = Inserisci percorso

links-gui-append-to-capture = Aggiungi all’acquisizione

links-gui-replace-capture = Sostituisci acquisizione

links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = Importa elenchi di collegamenti UTF-8 o un documento Metalink 4. Il limite è di 64 KiB e 128 voci.

links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = Un caricamento riuscito sostituisce il testo acquisito. In caso di annullamento o errore, il testo precedente è conservato.

links-gui-link-file = File di collegamenti

links-gui-load-file = Carica file

links-gui-no-directory = Nessuna cartella

links-gui-destination-directory = Cartella di destinazione

links-gui-prepare-a-batch = Prepara un gruppo

links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = Incolla un collegamento per riga, fino a 128 voci e 64 KiB. Il controllo salva la bozza senza scaricare. Le dimensioni sono ancora sconosciute.

links-gui-package = Gruppo

links-gui-batch-links-one-per-line = Collegamenti del gruppo, uno per riga

links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = Il testo incollato supera 64 KiB o contiene NUL. Nessun testo inserito. Riduci il testo.

links-gui-review-batch = Controlla gruppo

links-gui-batch-queue-and-inheritance = Coda e impostazioni ereditate del gruppo…

links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = Sono cambiati coda, profilo di trasferimento o impostazioni globali. Richiedi una nuova anteprima. Testo, nome, cartella e chiave per riprovare sono conservati.

links-gui-saved-batches = Gruppi salvati

links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = I gruppi preparati compaiono qui e si possono riaprire da qualsiasi client del profilo.

links-gui-reopen = Riapri

links-gui-record-not-observed-reload = Record non rilevato. Ricarica.

links-gui-unknown-size = Dimensione sconosciuta

links-gui-edit = Modifica

links-gui-batch-entries = Voci del gruppo

links-gui-edit-selected-entry = Modifica la voce selezionata

links-gui-back-to-entries = Torna alle voci

links-gui-invalid-origin-correct-this-entry-s-link = Origine non valida. Correggi il collegamento di questa voce.

links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = Le corrispondenze sono letterali. Il contenuto può essere diverso. Puoi conservare entrambe le voci con destinazioni diverse. Nessuna voce viene ignorata automaticamente.

links-gui-replace-link-optional = Sostituisci collegamento (facoltativo)

links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = Lascia vuoto per mantenere il collegamento privato. Il demone convalida il nuovo collegamento. Qui viene mostrata solo l’origine attuale.

links-gui-save-entry-changes = Salva modifiche alla voce

links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = Ci sono modifiche non salvate. L’accettazione del gruppo usa solo il controllo salvato.

links-gui-discard-local-edit = Scarta le modifiche locali

links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = Il record del lavoro è stato ritirato. I campi mostrano l’acquisizione originale salvata nel gruppo. I file sono conservati. Questa ricevuta non avvia né recupera alcun lavoro.

links-gui-view-receipt-in-library = Visualizza ricevuta nella Raccolta

links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = Questa voce ha già un lavoro. Modificare il controllo del gruppo non altera il file e non lo duplica.

links-gui-open-job-in-downloads = Apri lavoro in Download

links-gui-job-record = Record del lavoro

links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = Ispeziona il lavoro tramite UUID o ricarica il gruppo per ottenere il record attuale. L’acquisizione è conservata. Non sarà avviato un altro download.

links-gui-batches-new = Gruppi / nuovo

links-gui-save-or-discard-the-edit-before-returning-to-batches = Salva o scarta la modifica prima di tornare ai gruppi.

links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = Queste opzioni sono salvate. Modificare una coda non cambia il gruppo. Riconfigura applica una nuova revisione solo alle voci in attesa.

links-gui-select-all = Seleziona tutto

links-gui-deselect-all = Deseleziona tutto

links-gui-remove-batch = Rimuovi gruppo…

links-gui-reconfigure-pending-queue-and-options = Riconfigura la coda e le opzioni delle voci in attesa…

links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = Un altro client ha modificato il gruppo. Le modifiche locali sono conservate. Ricaricando, questi campi vengono sostituiti con i valori del controllo attuale.

links-gui-confirm-remove-this-batch = Conferma la rimozione del gruppo

links-gui-keep-batch = Mantieni gruppo

links-gui-save-selected-in-queue = Salva gli elementi selezionati in coda

links-gui-add-and-start-selected = Aggiungi e avvia gli elementi selezionati

links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = Salva conserva le nuove voci senza avviarle. Aggiungi e avvia fa partire anche i relativi lavori già accettati e trattenuti in coda. Gli altri lavori accettati non vengono riavviati.

links-gui-links-and-batches = Collegamenti e gruppi

links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = In attesa di conferma dal demone. La richiesta è conservata. Attendi prima di inviare un’altra operazione.

links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = Lettura locale in corso. Puoi aprire Download e gestire i lavori. L’acquisizione viene conservata fino al termine della lettura.

links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = Il sistema sta terminando la lettura annullata. Puoi modificare l’acquisizione. Attendi la fine prima di importare di nuovo.

links-gui-cancel-read = Annulla lettura

links-gui-retry-the-same-request = Riprova la stessa richiesta

links-gui-pending-entry-options = Opzioni delle voci in attesa

links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = Generale · opzioni esplicite salvate per le voci in attesa. Qui non si possono verificare le opzioni precedenti dei lavori accettati.

links-gui-review-updated = Controllo aggiornato.

links-gui-included = incluso

links-gui-excluded = escluso

links-gui-included-2 = Incluso

links-gui-include = Includi

links-gui-captured-file-name = Nome file acquisito

links-gui-file-name = Nome del file

links-gui-captured-directory = Cartella acquisita

links-gui-this-entry-s-directory = Cartella di questa voce

links-gui-discard-edit-and-reload = Scarta la modifica e ricarica

links-gui-reload-review = Ricarica il controllo

links-gui-import-complete = { $files ->
        [one] Un file importato. Controlla il testo e scegli Controlla gruppo. Nessun download avviato.
       *[other] { $files } file importati. Controlla il testo e scegli Controlla gruppo. Nessun download avviato.
    }

links-gui-submission-summary = Nuovi accettati: { $accepted } · Avviati: { $started } · Già accettati: { $existing } · Da correggere: { $rejected }

links-gui-no-own-cap-aggregate = Nessun limite proprio. Restano attivi i limiti complessivi

links-gui-policy-summary = { $mode } · massimo { $streams } flussi · { $rate }

links-gui-retired-receipt = Record ritirato · { $id } · r{ $previous } → r{ $revision } · ricevuta { $sequence }

links-gui-job-details = Record del lavoro r{ $revision } · { $state } · { $policy } · { $destination }

links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }

links-gui-with-sources = { $summary } · { $sources }

links-gui-batch-placement = Opzioni delle voci in attesa · { $queue } · Revisione delle voci in attesa r{ $revision } · { $priority } · { $origin } · { $policy } · Cartella: { $directory }

links-gui-retired-provenance = { $receipt } · Il collegamento e la destinazione acquisiti sono conservati. Non è possibile verificare la coda e il criterio applicati in precedenza.

links-gui-unobserved-provenance = UUID { $id } · Il collegamento e la destinazione acquisiti sono conservati. Senza il record attuale non si possono verificare coda e criterio applicati. Ispeziona l’UUID o ricarica.

links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · Criterio: { $policy } · Destinazione: { $directory }

links-gui-reconfigure-title = Riconfigura il gruppo «{ $name }» r{ $revision }

links-gui-configure-scope = Si applica a { $pending } voci in attesa, selezionate o meno. Le { $accepted } voci accettate conservano lavori e opzioni.

links-gui-new-directory-value = Nuova cartella: { $directory }

links-gui-apply-pending = Applica a { $pending } voci in attesa

links-gui-inherited-directory-value = Cartella ereditata dalla coda: { $directory }

links-gui-batch-counts = { $entries } voci · { $accepted } accettate

links-gui-reopen-name = Riapri il gruppo { $name }

links-gui-state-size = { $state } · { $size }

links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }

links-gui-toggle-row = Cambia inclusione della riga { $id }

links-gui-source-destination = { $source } · { $destination }

links-gui-entry-heading = Voce { $id }

links-gui-captured-origin-value = Origine acquisita: { $origin }

links-gui-origin-value = Origine: { $origin }

links-gui-selected-count = { $selected } selezionate su { $total } · Spazio totale sconosciuto

links-gui-remove-title = Rimuovi il gruppo «{ $name }»

links-gui-remove-consequence = Verranno conservati { $accepted } lavori accettati. Sarà rimosso solo il record del gruppo. Lavori e file vengono mantenuti.

links-gui-observation-unavailable = Nessuna lettura attuale dei collegamenti. L’acquisizione locale è conservata. Attendi una lettura valida dal demone prima di controllare o applicare modifiche.

links-gui-observation-last-known = Sono visualizzati gli ultimi gruppi e le ultime code conosciuti. Acquisizione e modifiche sono conservate. Attendi dati aggiornati dal demone prima di applicare modifiche.

links-tui-the-capture-changed-loaded-text-was-not = L’acquisizione è cambiata. Il testo caricato non è stato applicato. Importa di nuovo.

links-tui-tab-action-arrows-space-change-enter-apply = Tab: azione | Frecce/Spazio: cambia
    Invio: applica | Esc: indietro

links-tui-reading-esc-cancel-d-downloads-ctrl-c = Lettura in corso. Esc: annulla | d: Download
    Ctrl+C: esci

links-tui-waiting-esc-downloads-ctrl-c-quit = In attesa. Esc: Download | Ctrl+C: esci

links-tui-f2-esc-back-up-down-scroll = F2/Esc: indietro | ↑/↓: scorri

links-tui-up-down-pageup-pagedown-scroll-j-job = ↑/↓/PageUp/PageDown: scorri
    j: lavoro | Esc/Invio: indietro

links-tui-g-confirm-pending-options-esc-enter-back = g: conferma opzioni in attesa
    Esc/Invio: indietro senza applicare

links-tui-n-new-f-import-enter-open-d = n: nuovo | f: importa | Invio: apri
    d: Download

links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Invio: campo | Ctrl+G: coda
    Ctrl+O: criterio | F2: origini | Esc: gruppi

links-tui-tab-action-enter-line-button-esc-back = Tab: azione | Invio: riga/pulsante
    Esc: indietro | Ctrl+U: cancella percorsi

links-tui-space-mark-all-none-e-edit-v = Spazio: seleziona | */-: tutti/nessuno | e: modifica | v: opzioni
    Ctrl+G: coda | Ctrl+O: criterio | f: importa
    h: salva | i: avvia | j: lavoro | x: rimuovi | H: Raccolta

links-tui-tab-field-enter-apply-blank-url-keeps = Tab: campo | Invio: applica | URL vuoto: mantieni | Esc: indietro

links-tui-h-confirm-save-esc-back = h: conferma salvataggio | Esc: indietro

links-tui-i-confirm-start-esc-back = i: conferma avvio | Esc: indietro

links-tui-x-confirm-remove-batch-only-esc-back = x: conferma la rimozione del solo gruppo | Esc: indietro

links-tui-capture-values-and-sources = Valori e origini dell’acquisizione

links-tui-last-preview-draft-changed = Ultima anteprima. La bozza è cambiata

links-tui-no-daemon-values-ctrl-g-previews = Nessun valore dal demone. Ctrl+G: anteprima.

links-tui-0-no-job-cap-global-host-caps = 0 rimuove il limite del lavoro. Restano i limiti globali, dell’host e della coda.

links-tui-all-pending-including-edited-paths-names-kept = TUTTE le voci in attesa, anche i percorsi modificati.
    Nomi conservati. Voci accettate mantenute.
    La cartella delle voci in attesa sarà sostituita con quella della coda.

links-tui-options-of-all-pending-entries-only-each = Opzioni solo per TUTTE le voci in attesa.
    Ogni destinazione e la sua origine sono conservate.
    Voci e lavori accettati vengono mantenuti.

links-tui-applied-queue = Coda applicata

links-tui-priority = Priorità

links-tui-policy = Criterio

links-tui-directory = Cartella

links-tui-captured-destination = Destinazione acquisita

links-tui-captured-origin = Origine acquisita

links-tui-previous-applied-options-are-not-verifiable-from = L’acquisizione non permette di verificare le opzioni applicate in precedenza. La configurazione attuale del gruppo descrive solo le voci in attesa.

links-tui-retired-acceptance = Accettazione ritirata

links-tui-original-capture-data-not-current-job-options = Dati dell’acquisizione originale. Le opzioni attuali del lavoro possono essere diverse. La voce resta accettata e non crea un nuovo download.

links-tui-accepted-actual-job-options-j-opens-effective = Accettato: opzioni effettive del lavoro. j apre il criterio effettivo del lavoro.

links-tui-refresh-batch-or-press-j-to-inspect = Aggiorna il gruppo o premi j per ispezionare lo stesso UUID. La voce resta accettata.

links-tui-links-one-per-line-64kib = Collegamenti: uno per riga, fino a 64 KiB

links-tui-inherited-directory-field-unused = Cartella ereditata (campo non utilizzato)

links-tui-package-batch = Gruppo

links-tui-create-review-no-transfer = [ Crea controllo senza trasferire ]

links-tui-import-files = [ Importa file… ]

links-tui-utf-8-files-up-to8-one-per = Elenchi di collegamenti, Metalink 4

links-tui-reading-files-capture-is-kept = Lettura dei file. L’acquisizione è conservata

links-tui-esc-cancel-read = [ Esc: annulla lettura ]

links-tui-d-downloads-read-in-background = d: Download. Lettura in background

links-tui-no-batches-n-new-or-paste-links = Nessun gruppo. Usa n per crearlo o incolla i collegamenti.
    Controlla prima di avviare.

links-tui-batch = Gruppo

links-tui-selected = Selezionato

links-tui-full-destination-name = Destinazione e nome completi

links-tui-new-url-blank-keeps = Nuovo URL (vuoto per mantenere)

links-tui-stored-url-stays-private-change-destination-to = L’URL salvato rimane privato.
    Cambia destinazione per conservare entrambi.

links-tui-apply-revision = [ Applica revisione ]

links-tui-remove-batch-only = Rimuovi solo il gruppo

links-tui-save-selected = Salva selezionati

links-tui-start-selected = Avvia selezionati

links-tui-jobs-and-files-are-preserved = Lavori e file vengono conservati.

links-tui-duplicates-are-literal-evidence-not-identity-go = I duplicati indicano valori di testo uguali. Il contenuto può essere diverso. Torna indietro per conservarli entrambi con destinazioni diverse. I rifiuti sono indicati per riga. Dimensione sconosciuta.

links-tui-size-unknown = Dimensione sconosciuta

links-tui-retired = Ritirato

links-tui-error = Errore

links-tui-reload = Ricarica

links-tui-warning = Avviso

links-tui-ready = Pronto

links-tui-retired-acceptance-original-capture = Accettazione ritirata. Acquisizione originale

links-tui-policy-prepared = Criterio preparato localmente. Ctrl+G controlla la coda e l’ambito.

links-tui-pending-capture = Attendi la conferma in sospeso per i collegamenti. L’acquisizione è conservata.

links-tui-invalid-paste = Il testo incollato non è valido o supera 64 KiB. L’acquisizione è conservata. Dividi l’elenco o rimuovi i caratteri di controllo.

links-tui-invalid-input = Dati non validi o troppo lunghi. Correggi il campo. La bozza è conservata.

links-tui-no-pending-config = Nessuna voce in attesa da configurare. I lavori accettati conservano le proprie opzioni.

links-tui-no-pending-options = Nessuna voce in attesa. j apre le opzioni di ciascun lavoro.

links-tui-recipe-preview = Ctrl+G: controlla e accetta il profilo di trasferimento prima di creare il gruppo.

links-tui-incomplete-response = Risposta del gruppo incompleta. Mantieni la bozza e ispeziona la stessa richiesta prima di riprovare.

links-tui-batch-removed = Gruppo rimosso. Lavori e file conservati.

links-tui-retry-notice = Ripeti la stessa azione se necessario. Chiave e revisione sono conservate.

links-tui-read-cancelled = Lettura annullata. L’acquisizione è conservata.

links-tui-technical-error = Impossibile preparare la destinazione. Controlla il percorso. La bozza è conservata. Dettaglio tecnico (può essere abbreviato): { $detail }

links-tui-imported-count = { $files ->
    [one] { $files } file caricato. Controlla prima di creare. Nessun download avviato.
   *[other] { $files } file caricati. Controlla prima di creare. Nessun download avviato.
    }

links-tui-submission-counts = Accettati: { $accepted } · Avviati: { $started } · Rifiutati: { $rejected }

links-tui-field-value = { $label }: { $value }

links-tui-policy-values = { $mode } / { $streams } / { $rate }

links-tui-global-stamp = Riferimento globale r{ $revision }

links-tui-queue-stamp = Coda { $id } r{ $revision }

links-tui-identity = { $name }
    { $id }
    r{ $revision }

links-tui-queue-pending = { $name } r{ $revision } | { $pending } in attesa

links-tui-entry-identity = Gruppo { $id } r{ $revision } / voce { $entry }

links-tui-job-id = Lavoro: { $id }

links-tui-retired-record = { $label }: { $id } r{ $revision }

links-tui-queue-policy-snapshot = Stato della coda r{ $revision }: { $policy }

links-tui-queue-creation = Coda alla creazione: { $name } r{ $revision }

links-tui-append-capture = [ Aggiungi all’acquisizione ]

links-tui-replace-capture = [ Sostituisci acquisizione ]

links-tui-back-without-reading = [ Torna indietro senza leggere ]

links-tui-jobs = Lavori

links-tui-selection-count = { $selected }/{ $entries }

links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | { $rows } selezionate
    { $warnings } avvisi
    { $description }

links-tui-review-heading = { $name } | r{ $revision } | { $size }

links-tui-row-name = { $entry } { $name }

links-tui-submission-result = { $status }: { $problem }

links-tui-public-diagnostic-message = Messaggio diagnostico pubblico:

links-tui-public-diagnostic-action = Azione diagnostica pubblica:

links-tui-public-diagnostic-abbreviated = La diagnostica pubblica è già abbreviata. Il registro privato è conservato.

links-package-title = Pacchetti

links-package-none = Nessun pacchetto

links-package-legacy = Pacchetto non registrato all’accettazione

links-package-create = Crea pacchetto

links-package-rename = Rinomina pacchetto

links-package-assign = Assegna righe

links-package-remove = Rimuovi pacchetto vuoto

links-package-unconfirmed = La modifica non è stata confermata. Ispeziona il gruppo e i relativi pacchetti prima di decidere come procedere. La modifica non verrà reinviata.

links-package-scope = { $action } · Gruppo { $batch }, revisione { $revision } · Righe: { $rows }

links-package-label = { $name } (ID { $id })

links-package-row-accepted = Riga { $row } · Accettato: { $label }

links-package-row-pending = Riga { $row } · In attesa: { $label }

links-package-heading = Pacchetti del gruppo { $batch } · Revisione { $revision }

links-package-no-origin = Lavoro { $id }: gruppo di origine non registrato.

links-package-origin = Lavoro { $id } · Accettato dal gruppo { $batch }, riga { $row } · { $label }

links-package-invalid-name = [{ $code }] Inserisci un nome da 1 a 128 byte in UTF-8, senza caratteri di controllo o spazi iniziali o finali.

links-package-capacity = [{ $code }] Questo gruppo contiene già 16 pacchetti. Rimuovine uno inutilizzato prima di crearne un altro.

links-package-not-found = [{ $code }] Questo pacchetto non esiste nel gruppo. Controlla gli ID dei pacchetti presenti.

links-package-invalid-rows = [{ $code }] Specifica da 1 a 128 ID distinti di righe in attesa di questo gruppo.

links-package-entry-accepted = [{ $code }] Le righe già accettate conservano il pacchetto originale. Escludi la riga da questa modifica.

links-package-not-empty = [{ $code }] Sposta le righe in attesa fuori da questo pacchetto prima di rimuoverlo.

links-package-group = { $label } · Selezionate: { $selected } · In attesa: { $pending } · Accettate: { $accepted }

links-package-space = { $unknown ->
    [0] Righe in attesa selezionate · Totale in byte: { $bytes } · Dimensioni sconosciute: 0.
   *[other] Righe in attesa selezionate · Subtotale noto in byte: { $bytes } · Dimensioni sconosciute: { $unknown } · Totale sconosciuto.
    }

links-package-all-selected = Selezionate in tutti i pacchetti: { $count }. Il raggruppamento mantiene l’ordine di invio.

links-package-tui-open = P: pacchetti

links-package-tui-keys = ←/→: gruppo · ↑/↓: riga · Spazio: seleziona · N: crea · R: rinomina · A: assegna · D: rimuovi · F5: aggiorna · Esc: indietro

links-package-tui-name-keys = Invio: controlla · Esc: indietro

links-package-tui-confirm-keys = Y: applica · PgUp/PgDn: scorri · Esc: indietro. Dopo un conflitto o una modifica non confermata, F5 aggiorna e Invio controlla la nuova revisione.

links-package-tui-origin = F8 Origine

links-package-tui-origin-keys = F5: aggiorna · ↑/↓: scorri · Esc: indietro

links-package-cli-help = Ispeziona o modifica i pacchetti di un gruppo. Le modifiche richiedono la revisione rilevata del gruppo.

links-package-cli-list = Elenca i pacchetti e le righe alla revisione esatta richiesta del gruppo.

links-package-cli-origin = Ispeziona il gruppo di origine registrato per un lavoro.

links-package-cli-name = Nome del pacchetto: da 1 a 128 byte in UTF-8, senza spazi iniziali o finali.

links-package-cli-rows = ID espliciti delle righe in attesa, separati da virgole o spazi.

links-package-cli-revision = Usa la revisione rilevata del gruppo. In caso di conflitto, controlla di nuovo.

links-package-cli-none = Rimuovi l’assegnazione al pacchetto solo dalle righe elencate.

links-package-cli-package = ID positivo di un pacchetto del gruppo.

links-package-cli-reread = Le letture dei pacchetti e del gruppo non corrispondono più alla stessa revisione. Ispeziona il gruppo di nuovo.

links-package-refresh = Aggiorna pacchetti

links-package-back = Indietro

links-package-confirm = Conferma modifica

links-package-name = Nome pacchetto

links-package-mark-row = Seleziona o deseleziona la riga

links-package-inspect-origin = Ispeziona il gruppo di origine

links-package-pending = In attesa di conferma…

links-package-review = Controlla la modifica del pacchetto

links-package-detail-stale = Il gruppo è cambiato. Aggiorna i pacchetti e controlla la bozza prima di applicarla.

links-package-marks = Righe selezionate: { $rows }

links-package-prev = Gruppo precedente

links-package-next = Gruppo successivo

links-gui-drop-occupied = Termina o chiudi l’editor attuale o l’operazione in attesa, poi rilascia di nuovo i collegamenti. La posizione e l’acquisizione sono conservate.

links-gui-drop-line = Il collegamento rilasciato alla riga { $line } non è un URL HTTP(S) valido privo di credenziali oppure supera 8192 byte. Non è stato aggiunto nulla.

links-gui-drop-invalid = Rilascia uno o più collegamenti HTTP(S) senza credenziali. Non è stato aggiunto nulla.

links-gui-drop-read-failed = Liquid non è riuscito a leggere i dati rilasciati. La bozza è conservata. Rilascia di nuovo i collegamenti oppure copiali e incollali in Collegamenti.

links-gui-drop-limit = L’acquisizione supererebbe 128 collegamenti o 64 KiB. Riduci l’elenco e rilascialo di nuovo. Non è stato aggiunto nulla.

links-gui-drop-controls = L’acquisizione attuale contiene caratteri di controllo. Modificala prima di rilasciare i collegamenti. Non è stato aggiunto nulla.

links-gui-drop-prepared = I collegamenti rilasciati sono stati aggiunti all’acquisizione. Controlla l’elenco prima di salvare un gruppo.

links-gui-drop-dismiss = Chiudi avviso

clipboard-title = Appunti

clipboard-watch = Monitora i collegamenti copiati (F9)

clipboard-suspend = Monitoraggio appunti attivo · Interrompi (F9)

clipboard-https = Solo HTTPS

clipboard-review = Aggiungi alla bozza il collegamento copiato

clipboard-added = Collegamento copiato aggiunto alla bozza. Controlla prima di salvare.

clipboard-unavailable = Il monitoraggio non è disponibile in questa sessione. Incolla i collegamenti nella bozza.

clipboard-starting = Connessione agli appunti…

clipboard-finish-editor = Termina la modifica o l’operazione in corso, poi aggiungi alla bozza il collegamento copiato.

clipboard-tui-paste = F8 Incolla
clipboard-tui-append = F8 Aggiungi
clipboard-tui-appended = Testo aggiunto. Rivedi prima di salvare.
clipboard-tui-ssh = Appunti disabilitati via SSH.
clipboard-tui-reading = Lettura degli appunti…
clipboard-tui-paste-failed = Testo non incollato. Prova a ricopiarlo.
clipboard-tui-start = F9 Monitora i link copiati

clipboard-tui-unavailable = Incolla manualmente · F9: riprova il monitoraggio

clipboard-tui-starting = Connessione agli appunti · F9: interrompi

clipboard-tui-active = Monitoraggio appunti attivo · F9: interrompi

clipboard-tui-https = HTTPS, senza ? o # · Ctrl+T: filtra

clipboard-tui-http = HTTP/HTTPS, senza ? o # · Ctrl+T: filtra

clipboard-tui-review = Ctrl+Y: aggiungi il collegamento copiato alla bozza

clipboard-rule = Collegamenti HTTP(S) senza credenziali, query o frammento.

clipboard-stopping = Interruzione del monitoraggio degli appunti…

clipboard-failed = Impossibile monitorare gli appunti. Controlla i permessi della sessione, riprova o incolla manualmente.

clipboard-tui-failed = Errore negli appunti · F9: riprova, oppure incolla manualmente

clipboard-tui-permission = Controlla il permesso o incolla · F9: riprova

clipboard-permission = Consenti a Liquid di leggere gli appunti nelle impostazioni di sistema oppure incolla manualmente i collegamenti.

links-metalink-invalid = Per ogni file in un documento Metalink 4 servono un nome semplice, uno SHA-256 dell’intero file e da uno a cinque URL HTTP(S). ({ $code })

links-metalink-separate = Importa ciascun documento XML separatamente in un’acquisizione vuota.

links-metalink-reference = SHA-256 del Metalink: { $hash } · URL alternativi: { $count }

links-xml-invalid = Usa un solo documento Metalink 4 in UTF-8 senza DTD. Il limite è di 64 KiB e 4.096 nodi XML. ({ $code })
