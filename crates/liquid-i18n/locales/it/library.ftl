## Library. Missing translations use the English catalog.

library-common-cursor-stale = La Libreria è cambiata. Torna alla prima pagina conservando la ricerca. ({ $code })

library-common-invalid-query = Controlla la richiesta. La ricerca accetta fino a 256 byte e ogni pagina deve contenere da 1 a 32 record. ({ $code })

library-common-conflict = Il record è cambiato. Controlla la revisione corrente prima di confermare un’altra azione. ({ $code })

library-common-retired = Il record è stato rimosso. L’accettazione è stata conservata e il file non è stato eliminato. ({ $code })

library-common-not-found = Il record non esiste. Aggiorna la Libreria e seleziona un altro UUID. ({ $code })

library-common-not-retirable = L’operazione è ancora eseguibile o recuperabile. Puoi rimuovere solo i record completati o annullati senza un processo di trasferimento attivo. ({ $code })

library-common-not-in-library = Il record non rientra nel filtro della Libreria. Controlla il suo stato corrente. ({ $code })

library-common-invalid-path = Questa posizione locale non è supportata. Verifica il percorso assoluto e il tipo. ({ $code })

library-common-missing = Il file o la cartella non è più disponibile. Ripristina la posizione o esamina la destinazione. ({ $code })

library-common-access-denied = Impossibile accedere alla posizione. Controlla i permessi prima di richiedere un’altra azione. ({ $code })

library-common-artifact-unavailable = Impossibile verificare la posizione. Controlla il file e la cartella che lo contiene. ({ $code })

library-common-artifact-changed = L’oggetto corrente è cambiato. Esaminalo prima di aprirlo. Il contenuto non è stato verificato. ({ $code })

library-common-not-published = Nessun file pubblicato ha dati di identificazione sufficienti. Aprire la cartella è un’azione separata. ({ $code })

library-common-local-busy = Un’azione locale è in sospeso. Attendi il risultato senza ripeterla. ({ $code })

library-common-local-unavailable = Il processo per le azioni locali non è disponibile. La richiesta di apertura in sospeso potrebbe essere già stata inviata. Non ripetere automaticamente il tentativo. ({ $code })

library-common-local-unsupported = L’apertura nativa non è stata verificata su questa piattaforma. Usa la verifica senza apertura o consulta la posizione nell’ispettore. ({ $code })

library-common-local-rejected = Il sistema non ha accettato l’azione. Controlla la posizione prima di richiederla di nuovo. ({ $code })

library-common-local-service-unavailable = Il servizio desktop per questa azione non è disponibile. Controlla il portale desktop o il gestore di file della sessione. ({ $code })

library-common-local-cancelled = Il portale desktop ha annullato la richiesta. Ripetila solo se vuoi aprire il file o la cartella. ({ $code })

library-common-local-outcome-unknown = La conferma del desktop è andata persa. Prima di ripetere la richiesta, verifica se si è aperta un’applicazione. Liquid non ripeterà automaticamente il tentativo. ({ $code })

library-common-public-diagnostic = { $guidance }
    Messaggio pubblico: { $message }
    Azione pubblica: { $action }
    { $notice }

library-common-completed = Completato

library-common-history = Cronologia

library-common-date-not-recorded = Data non registrata

library-common-date-unavailable = Data al di fuori dell’intervallo supportato

library-common-recorded-utc = { $date } UTC

library-common-open-file = Apri il file

library-common-reveal-file = Mostra il file nella cartella

library-common-open-directory = Apri la cartella

library-common-probe = Verifica senza aprire

library-common-dispatch = Invia al sistema

library-common-validated = Verifica eseguita senza aprire applicazioni. Il contenuto non è stato verificato.

library-common-submitted = Inviato al sistema. L’apertura non è confermata e il contenuto non è stato verificato.

library-common-receipt = Record rimosso: { $id } r{ $previous } → r{ $revision } · sequenza { $sequence }

library-common-receipt-scope = Ricevuta dell’operazione senza un’attività eseguibile o una posizione del file. Consultarla non avvia download né apre applicazioni.

library-common-local-result = Azione locale: { $id } r{ $revision } · { $action } · { $mode }

library-cli-page = Libreria r{ $revision }: { $first }–{ $last } / { $total }

library-cli-row = { $id } | { $state } | { $name }

library-cli-older = Cursore dei record meno recenti: { $cursor }

library-cli-newer = Cursore dei record più recenti: { $cursor }

library-cli-transport = La risposta non è stata confermata. Aggiorna gli stessi risultati prima di riprovare. Diagnostica tecnica: { $detail }

library-cli-local-pending = L’azione locale non ha un esito confermato e potrebbe essere già stata inviata al sistema. Non ripeterla automaticamente.

library-cli-artifact-target = Posizione osservata: { $id } r{ $revision }: { $path }

library-cli-help-about = Consulta la Libreria e la cronologia e richiedi azioni locali esplicite.

library-cli-help-list = File completati. --history include le operazioni annullate, non riuscite o interrotte.

library-cli-help-inspect = Esamina il record o la ricevuta di rimozione senza aprire file.

library-cli-help-retire = Rimuovi solo il record, conservando il file e l’identità dell’accettazione.

library-cli-help-open = Richiedi l’apertura del file pubblicato. --probe effettua solo una verifica.

library-cli-help-locate = Richiedi che il sistema mostri il file pubblicato nella cartella. --probe effettua solo una verifica.

library-cli-help-open-directory = Richiedi l’apertura della cartella di destinazione indipendentemente dall’apertura del file.

library-cli-help-id = UUID esatto del record.

library-cli-help-revision = Revisione consultata, indicata esplicitamente. Non viene mai sostituita automaticamente.

library-cli-help-history = Includi i record annullati, non riusciti e interrotti.

library-cli-help-search = Nome o UUID completo. Un UUID rimosso restituisce solo la ricevuta tecnica.

library-cli-help-limit = Dimensione della pagina da 1 a 32.

library-cli-help-cursor = Cursore JSON restituito dalla Libreria per i record meno recenti o più recenti. Conserva ricerca, filtro e dimensione della pagina.

library-cli-help-probe = Esegui il controllo senza aprire applicazioni né verificare il contenuto del file.

library-gui-finish-pending = Completa l’azione in sospeso o scegli di conservare il record nella conferma corrente prima di consultare un’altra ricevuta.

library-gui-reconnected = Connessione ristabilita. Aggiorna la Libreria prima di un’altra azione. Ricerca, conferma e posizione sono state conservate.

library-gui-retired = Record rimosso. I file finali e parziali sono stati conservati. Aggiorna i risultati per continuare.

library-gui-unknown-size = Dimensione sconosciuta

library-gui-record = Record della Libreria

library-gui-back-results = Torna ai risultati

library-gui-receipt-limit = Questa ricevuta conserva l’identità dell’operazione. Non contiene un’attività eseguibile né la posizione di un file. Consultarla non avvia un altro download.

library-gui-select-record = Seleziona un record.

library-gui-unknown = Sconosciuto

library-gui-integrity-history = La pubblicazione e l’integrità registrate si riferiscono al momento della pubblicazione. L’esame del file attuale ne verifica l’identità e la dimensione senza ricalcolare né verificare il contenuto.

library-gui-open-file = Apri il file

library-gui-reveal-file = Mostra il file nella cartella

library-gui-probe-file = Verifica identità e dimensione

library-gui-open-directory = Cartella di destinazione

library-gui-retire = Rimuovi record…

library-gui-confirm-retirement = Conferma la rimozione del record

library-gui-retirement-scope = I file finali e parziali vengono conservati insieme alle richieste originali del gruppo, alle ricevute e alle chiavi accettate. Il WAL e i backup precedenti non vengono cancellati in modo sicuro.

library-gui-retire-keep-files = Rimuovi questo record e conserva i file

library-gui-keep-record = Conserva il record

library-gui-verification-none = Non è stato fornito un riferimento esterno. Un’impronta locale non dimostra l’autenticità.

library-gui-verification-pending = Il confronto con il riferimento non è stato completato al momento della pubblicazione.

library-gui-verification-matched = Il riferimento fornito corrispondeva al momento della pubblicazione. Questo non dimostra il contenuto attuale né l’autenticità.

library-gui-verification-mismatch = Il riferimento non corrispondeva. Il file non è stato pubblicato come file completo verificato.

library-gui-file-validated-directory = La cartella di destinazione è stata controllata. Nessun contenuto dei file è stato verificato e nessuna richiesta di apertura è stata inviata al sistema.

library-gui-file-validated = L’identità e la dimensione attuali sono state controllate. Il contenuto non è stato verificato e nessuna richiesta di apertura è stata inviata al sistema.

library-gui-file-submitted = Il sistema ha accettato la richiesta esplicita. Non è confermato che un’applicazione abbia aperto o mostrato il file. Il contenuto non è stato verificato.

library-gui-workspace = Libreria

library-gui-heading = Libreria e cronologia

library-gui-search-label = Cerca per nome o UUID, fino a 256 byte

library-gui-refresh = Aggiorna

library-gui-search-help = Cerca per nome o UUID completo e premi Invio o Aggiorna. Per un UUID il cui record è stato ritirato appare solo la ricevuta. Fino a 32 record per pagina. Le date storiche mancanti rimangono vuote.

library-gui-query-draft = I risultati non riflettono ancora la ricerca modificata.

library-gui-catalog-stale = Questi sono gli ultimi risultati conosciuti o sono intervenute modifiche. Aggiorna dalla prima pagina. La ricerca e la posizione vengono mantenute fino a una risposta valida.

library-gui-local-pending = Azione locale in sospeso. In attesa del risultato, Liquid non invierà un'altra richiesta di attivazione.

library-gui-command-pending = In attesa della risposta del demone. La query e il record selezionato vengono mantenuti.

library-gui-local-slow = Il sistema sta impiegando tempo. L'azione resta in sospeso. Cambiare sezione non la annulla né la ripete.

library-gui-results = Risultati della libreria

library-gui-empty = Nessun record tra questi risultati. Modifica il filtro o la ricerca e aggiorna.

library-gui-receipt-help = Ricevuta tecnica. Non conserva attività eseguibili né percorsi di file. Modifica la ricerca per esaminare un altro record.

library-gui-first = Prima pagina

library-gui-previous = Precedente

library-gui-next = Avanti

library-gui-file-scope = La risposta locale non corrisponde all'azione richiesta. Non ripetere automaticamente l'attivazione. Controlla il risultato.

library-gui-page-scope = La risposta della libreria non corrisponde alla query e alla pagina richieste. Aggiorna la prima pagina. I risultati precedenti vengono mantenuti.

library-gui-retirement-scope-error = La ricevuta non corrisponde al record confermato. Esamina quell'UUID prima di decidere se ritirare un altro record.

library-gui-artifact-scope = La destinazione ricevuta non corrisponde al record selezionato. Aggiorna la libreria prima di un'altra azione locale.

library-gui-unavailable = Questi risultati non sono ancora stati letti. Collegati al demone e scegli Aggiorna.

library-gui-page-empty = 0 / { $total } · r{ $revision }

library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }

library-gui-row-title = { $name } · { $state } · { $size }

library-gui-record-identity = { $name } · { $id } r{ $revision }

library-gui-retirement-identity = Ritira il record “{ $name }” · { $id } r{ $revision }

library-gui-history-order = Ordine nella cronologia: { $order } · { $date }

library-gui-value = { $value }

library-gui-destination = Destinazione: { $path }

library-gui-recorded-size = Dimensione registrata: { $size }

library-gui-hash-completion = SHA-256 al completamento: { $hash }

library-gui-hash-reference = SHA-256 di riferimento: { $hash }

library-gui-receipt = Record ritirato · { $id } · r{ $previous } → r{ $revision } · ricevuta { $sequence }

library-tui-help-pending = In attesa dell'operazione, senza ripetere l'azione
    Ctrl+C/q Esci dal client senza annullare nel sistema

library-tui-help-search = Invio Cerca per nome o UUID Esc Mantieni testo
    Durante la digitazione, h e la virgola inseriscono i rispettivi caratteri

library-tui-help-list = / Cerca t Filtra n Meno recenti b Più recenti
    Invio Esamina o Apri f Individua d Cartella x Ritira
    r Aggiorna prima pagina Esc Indietro , Impostazioni

library-tui-help-receipt = / Cerca per nome o UUID r Aggiorna t Filtra
    Su/Giù Scorri Esc Indietro , Impostazioni
    Ricevuta dell'operazione, sola lettura

library-tui-help-inspect = Su/Giù Scorri o Apri f Individua d Cartella
    x Ritira r Aggiorna Esc Libreria , Impostazioni

library-tui-help-retire = x Conferma ritiro del record
    Esc/Invio Mantieni record Su/Giù Scorri

library-tui-help-local = Tab Modalità/Invia/Indietro Spazio Cambia modalità
    Su/Giù Dettagli Invio Scegli Esc Indietro

library-tui-help-diagnostic = Su/Giù Scorri · v/Esc/Invio Indietro senza applicare

library-tui-diagnostic-title = Diagnostica della libreria, contesto conservato

library-tui-diagnostic-open = v Mostra diagnostica completa conservando il contesto

library-tui-search-label = Cerca per nome o UUID

library-tui-query = { $filter } | { $search }

library-tui-draft-search = Ricerca in modifica: { $search }{ $cursor }

library-tui-page-range = r{ $revision } { $first }–{ $last } di { $total } record{ $stale }

library-tui-refresh-required = (aggiornamento necessario)

library-tui-no-records = Nessun record corrispondente. t cambia filtro.

library-tui-loading = Caricamento dei record della libreria…

library-tui-record-retired = Record rimosso

library-tui-receipt-revisions = Revisione r{ $previous } → r{ $revision }

library-tui-receipt-sequence = Numero progressivo della ricevuta: { $sequence }

library-tui-receipt-identity = Questa ricevuta conserva l'identità di un'operazione accettata.

library-tui-receipt-no-location = Non contiene attività eseguibili né percorsi di file.

library-tui-receipt-no-effects = Esaminare la ricevuta non avvia download né apre applicazioni.

library-tui-receipt-other-query = Cerca per nome o UUID completo per esaminare un altro record.

library-tui-bytes = Byte ricevuti: { $received } · Totale in byte: { $total }

library-tui-unknown = sconosciuto

library-tui-history-order = Posizione nella cronologia: { $ordinal } · Data: { $date }

library-tui-historical-evidence = La pubblicazione e gli hash documentano lo stato precedente.

library-tui-action-identity-check = La presenza e l'identità attuali vengono verificate quando richiedi esplicitamente l'azione.

library-tui-no-content-recheck = L'apertura o la verifica preliminare del file non ripete la convalida del contenuto.

library-tui-local-hash = SHA-256 locale: { $hash }

library-tui-reference-hash = SHA-256 di riferimento: { $hash }

library-tui-unavailable = non disponibile

library-tui-not-supplied = non fornito

library-tui-verification = Verifica storica: { $verification }

library-tui-retire-title = Ritirare il record dalla libreria?

library-tui-retire-file-kept = Il file scaricato viene conservato.

library-tui-retire-keys-kept = Le righe di lotto accettate e le identità delle richieste vengono conservate.

library-tui-retire-no-erasure = Il ritiro non equivale alla cancellazione sicura. I backup precedenti e il WAL possono conservare la cronologia.

library-tui-retire-confirm = [ x Ritira questo record ]

library-tui-retire-back = Esc/Invio mantiene il record.

library-tui-local-identity = Per le azioni sui file viene verificata l'identità storica.

library-tui-local-unverified = Il contenuto attuale non viene verificato.

library-tui-local-mode = Modalità: { $mode }

library-tui-probe-submit = [ Verifica soltanto, senza aprire applicazioni ]

library-tui-dispatch-submit = [ Invia al sistema ]

library-tui-local-back = [ Indietro, mantieni record ]

library-tui-probe-result = Convalida completata senza aprire applicazioni. Il contenuto attuale non è stato verificato.

library-tui-dispatch-result = Richiesta inviata al sistema. L'apertura non è confermata e il contenuto attuale non è stato verificato.

library-tui-local-delayed = Azione locale in ritardo, forse già inviata. Attendi senza ripetere l'azione.

library-tui-retired-notice = Record ritirato: { $id } r{ $revision }. File conservato. Aggiorna la prima pagina.

library-tui-page-mismatch = Conferma inattesa della pagina della libreria. Aggiorna la prima pagina.

library-tui-retirement-mismatch = Ricevuta di ritiro inattesa. Mantieni la selezione corrente ed esamina il risultato prima di riprovare.

library-tui-target-mismatch = Destinazione del file inattesa. Aggiorna il record della libreria.

library-tui-local-mismatch = Risultato inatteso dell'azione locale. Esaminalo prima di un'altra azione.

library-tui-no-published-file = Nessun file pubblicato con identità registrata nella cronologia. Per aprire la cartella di destinazione usa l'azione separata (d).

library-tui-search-limit = La ricerca accetta fino a 256 byte senza caratteri di controllo.

library-tui-cannot-retire = Puoi ritirare solo record completati o annullati senza un esecutore attivo. Annulla prima le attività recuperabili.

library-tui-technical = Impossibile completare l'operazione. Mantieni la selezione corrente ed esamina il risultato prima di riprovare. Dettaglio tecnico, eventualmente abbreviato: { $detail }

library-cli-cursor-too-long = Il cursore supera 1024 byte. Usa il cursore JSON restituito dalla libreria.

library-cli-cursor-invalid = Usa il cursore JSON restituito dalla libreria e mantieni ricerca, filtro e dimensione della pagina.

library-common-diagnostic-scroll = Su/Giù Scorri | F5 Esamina lo stesso UUID | Esc Indietro

library-gui-archive-empty = Qui troverai i download completati.

library-gui-history-empty = La cronologia dei download è ancora vuota.
