## Cli. Missing translations use the English catalog.

cli-cmd-profiles = Gestisci i profili di trasferimento per le nuove operazioni accettate.

cli-cmd-profiles-list = Elenca i profili di trasferimento salvati.

cli-cmd-profiles-inspect = Mostra i campi e la revisione di un profilo di trasferimento.

cli-cmd-profiles-create = Crea un profilo di trasferimento riutilizzabile.

cli-cmd-profiles-edit = Modifica i campi selezionati di un profilo. Le operazioni già accettate mantengono le proprie opzioni.

cli-cmd-profiles-remove = Rimuovi il profilo con l’UUID e la revisione indicati.

cli-cmd-transfer-defaults = Consulta e modifica le impostazioni predefinite ereditabili per i trasferimenti.

cli-cmd-transfer-defaults-get = Mostra le impostazioni predefinite attuali per i trasferimenti e la relativa revisione.

cli-cmd-transfer-defaults-set = Aggiorna le impostazioni predefinite di trasferimento indicate.

cli-cmd-options = Visualizza in anteprima, applica o reimposta le opzioni di un’operazione ferma.

cli-cmd-options-preview = Mostra le opzioni effettive e le rispettive origini senza modificare l’operazione.

cli-cmd-options-apply = Applica le modifiche alla revisione dell’operazione appena consultata.

cli-cmd-options-reset = Riapplica i campi selezionati del profilo corrente. Se non specifichi alcun campo, l’operazione rimane invariata.

cli-cmd-links = Prepara, esamina e accetta gruppi di collegamenti.

cli-cmd-links-create = Prepara e salva un gruppo senza avviare download. Legge fino a otto file UTF-8. Usa - per leggere dallo standard input.

cli-cmd-links-list = Elenca i gruppi salvati in questo profilo.

cli-cmd-links-inspect = Esamina le voci, la selezione, gli elementi che indicano duplicati e i risultati con i dati sensibili oscurati.

cli-cmd-links-queue = Modifica la coda e le opzioni delle righe in attesa. Le righe già accettate mantengono le operazioni associate.

cli-cmd-links-edit = Modifica la destinazione o indica un nuovo URL senza mostrare quello precedente.

cli-cmd-links-select = Seleziona o deseleziona le righe per ID. Usa --all per includere l’intero gruppo consultato.

cli-cmd-links-submit = Accetta le righe selezionate. Usa --hold per salvarle senza avviare i trasferimenti oppure --start per avviarli.

cli-cmd-links-remove = Rimuovi i metadati del gruppo e conserva le operazioni e i file associati.

cli-cmd-replace-source = Sostituisci la sorgente e ricomincia da zero, conservando il file parziale e il riferimento SHA-256.

cli-cmd-renew-source = Riprendi con un collegamento rinnovato solo dopo aver verificato di nuovo che la rappresentazione della risorsa sia la stessa.

cli-cmd-policy = Modifica i campi selezionati del criterio di un’operazione ferma o in coda.

cli-cmd-mirrors = Sostituisci fino a quattro sorgenti alternative. Ometti tutti gli URL per svuotare l’elenco.

cli-cmd-limits = Consulta e modifica i limiti condivisi del profilo.

cli-cmd-limits-show = Mostra i limiti di risorse e di velocità del profilo.

cli-cmd-limits-set = Applica i limiti indicati e conserva i campi omessi.

cli-cmd-storage = Consulta o modifica le quote logiche di archiviazione per categoria.

cli-cmd-storage-quotas = Gestisci i limiti e le prenotazioni di spazio per i metadati del profilo.

cli-cmd-storage-quotas-show = Mostra le quote logiche, i byte utilizzati e le prenotazioni di spazio.

cli-cmd-storage-quotas-set = Aggiorna le quote logiche in byte. Ridurre una quota preserva le prenotazioni esistenti.

cli-cmd-events = Segui le modifiche registrate in formato NDJSON e ripeti la sincronizzazione quando il cursore scade.

cli-cmd-daemon-stop = Richiedi l’arresto ordinato del daemon di questo profilo.

cli-cmd-tui = Apri il terminale interattivo con Download, Collegamenti, Code, Libreria, Impostazioni e Automazioni.

cli-arg-id = UUID del record da consultare o modificare.

cli-arg-batch = UUID del gruppo esaminato.

cli-arg-revision = Revisione del record consultato. In caso di conflitto, verifica di nuovo la revisione corrente.

cli-arg-name = Nome da mostrare nelle interfacce.

cli-arg-directory = Cartella di destinazione per le nuove operazioni accettate.

cli-arg-queue = UUID della coda di destinazione.

cli-arg-links-create-inherit-directory = Usa la cartella della coda e memorizza le opzioni ereditate al momento della preparazione del gruppo.

cli-arg-links-queue-inherit-directory = Sostituisci la cartella di tutte le righe in attesa, comprese quelle modificate, conservando i nomi dei file.

cli-arg-inputs = Percorsi dei file di collegamenti in UTF-8 oppure il solo carattere - per leggere dallo standard input.

cli-arg-output = Percorso del file di destinazione.

cli-arg-url = URL HTTP o HTTPS della risorsa.

cli-arg-urls = Fino a quattro URL di sorgenti di cui si possa verificare l’equivalenza.

cli-arg-inherit-name = Usa la cartella ereditata con questo nome di file.

cli-arg-options-reset-mode = Riapplica la modalità del profilo corrente.

cli-arg-options-reset-streams = Riapplica il limite di flussi del profilo corrente.

cli-arg-options-reset-rate = Riapplica il limite di velocità del profilo corrente.

cli-arg-transfer-defaults-set-no-directory = Rimuovi la cartella predefinita del profilo.

cli-arg-jobs-control-action = Azione da esaminare o applicare alla selezione.

cli-arg-jobs-list-state = Filtra per stato dell’operazione.

cli-arg-jobs-list-search = Nome letterale o UUID da cercare, fino a 256 byte.

cli-arg-jobs-list-queue = Filtra per UUID della coda. Ometti il valore per includere tutte le code.

cli-arg-jobs-list-limit = Numero massimo di record per pagina, da 1 a 32.

cli-arg-jobs-list-cursor = Cursore JSON di una pagina precedente. Mantieni invariati il filtro, la ricerca, la coda e la dimensione della pagina.

cli-arg-row = ID della riga del gruppo.

cli-arg-links-select-value = Usa yes per selezionare le righe oppure no per deselezionarle.

cli-arg-links-select-rows = ID delle righe consultate, separati da virgole.

cli-arg-links-select-all = Applica la selezione a tutte le righe consultate.

cli-arg-links-submit-hold = Salva le operazioni selezionate senza avviare i trasferimenti.

cli-arg-links-submit-start = Avvia i trasferimenti per le operazioni accettate.

cli-arg-active-jobs = Limite di operazioni attive del profilo, da 1 a 64. Il valore iniziale è 4.

cli-arg-global-streams = Numero massimo di flussi simultanei per questo profilo.

cli-arg-host-streams = Numero massimo di flussi simultanei per host.

cli-arg-volume-writers = Numero massimo di trasferimenti che possono scrivere contemporaneamente sullo stesso volume.

cli-arg-global-rate = Limite globale di velocità per i dati utili in byte/s. Usa 0 per rimuovere il limite.

cli-arg-host-rate = Limite di velocità per i dati utili di ciascun host in byte/s. Usa 0 per rimuovere il limite.

cli-arg-job-json-bytes = Quota in byte per le operazioni serializzate.

cli-arg-metadata-bytes = Quota in byte per i metadati ausiliari.

cli-arg-ledger-bytes = Quota in byte per i registri persistenti degli intervalli già scritti.

cli-arg-event-bytes = Quota in byte per gli eventi conservati.

cli-arg-events-after = Numero di sequenza dell’ultimo evento elaborato.

cli-arg-events-format = Formato di uscita degli eventi, ndjson.

cli-arg-events-once = Leggi una volta e termina.

cli-arg-tui-ascii = Usa caratteri ed etichette ASCII.

cli-arg-tui-screen-reader = Ridisegna per intero ogni vista principale durante la navigazione con un lettore di schermo.

cli-shell-usage = Uso:

cli-shell-commands = Comandi

cli-shell-arguments = Argomenti

cli-shell-options = Opzioni

cli-shell-help = Mostra la guida.

cli-shell-version = Mostra la versione.

cli-shell-help-command = Mostra la guida per il comando specificato.

cli-shell-default = [predefinito: { $values }]

cli-shell-choices = [valori possibili: { $values }]

cli-cmd-browser-plan = Mostra un’anteprima della registrazione dell’host per questo profilo.

cli-cmd-browser-apply = Registra l’host con l’hash esatto dell’anteprima.

cli-cmd-browser-review-removal = Verifica l’identità dell’installazione che verrebbe rimossa da questo profilo.

cli-cmd-browser-remove = Rimuovi l’installazione dell’utente che corrisponde all’UUID verificato.

cli-arg-intake = Percorso assoluto di una cartella esistente per i download del browser.

cli-arg-browser-apply-plan = Hash SHA-256 restituito da browser plan per queste impostazioni.

cli-arg-installation-id = UUID restituito da browser review-removal per questo profilo.

cli-input-preview-inherit = Usa options apply/reset per ereditare i campi con un'anteprima.

cli-input-choose-destination = Scegli una destinazione esplicita o un nome ereditato.

cli-input-queue-required = Specifica --queue per ereditare i campi.

cli-input-output-required = Specifica --output.

cli-input-runtime = Impossibile avviare l'ambiente di esecuzione del client.

cli-input-destination-file = Indica un file di destinazione.

cli-input-current-directory = Impossibile determinare la cartella attuale.

cli-input-hash = SHA-256 non valido.

cli-input-resource-unavailable = Risorsa non disponibile.

cli-input-changed-resource = La risorsa HTTP o lo SHA-256 atteso è cambiato. Controlla di nuovo la risorsa individuata.

cli-input-changed-preview = L'anteprima è cambiata. Controlla la nuova scansione.

cli-input-selection-index = Selezione non valida. Usa indici positivi a partire da 1.

cli-input-duplicate-index = Selezione duplicata. Includi ogni indice una sola volta.

cli-input-unknown-index = Indice sconosciuto. Seleziona un indice dall'anteprima attuale.

cli-parse-unknown-option = Argomento sconosciuto.

cli-parse-unknown-command = Sottocomando sconosciuto.

cli-parse-command-required = Scegli un sottocomando.

cli-parse-required = Specifica gli argomenti obbligatori.

cli-parse-conflict = Questi argomenti non possono essere usati insieme.

cli-parse-value = Controlla il valore e il numero di voci per questo argomento.

cli-parse-suggestion = Intendevi usare { $option }?

cli-parse-help = Usa --help con questo comando per vedere le opzioni e i valori accettati.

cli-cmd-appearance = Consulta o modifica la densità dell’elenco e la conferma di chiusura del profilo.
cli-arg-appearance-compact = Usa un elenco compatto sul desktop e nel terminale.
cli-arg-appearance-confirm-exit = Chiedi conferma se ci sono trasferimenti attivi.
cli-appearance-conflict = Un altro client ha modificato le impostazioni. Controlla i valori prima di salvare di nuovo.
cli-appearance-toggle = Tab Scegli   Invio / Spazio Cambia
