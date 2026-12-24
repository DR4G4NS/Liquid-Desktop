## Uploads. Missing translations use the English catalog.

tools-uploads-op-destinations = Destinazioni

tools-uploads-op-add-destination = Configura la destinazione

tools-uploads-op-remove-destination = Rimuovi la destinazione

tools-uploads-op-start = Carica un file locale

tools-uploads-op-jobs = Fasi di upload

tools-uploads-op-status = Esamina l’upload

tools-uploads-op-pause = Metti in pausa l’upload

tools-uploads-op-resume = Riprendi l’upload

tools-uploads-op-abort = Annulla e rimuovi i dati temporanei remoti

tools-uploads-op-confirm-remote = Verifica e accetta l’esito incerto di MOVE

tools-uploads-op-retire = Rimuovi il record e conserva i file

tools-uploads-op-publish-link = Crea una copia condivisa temporanea

tools-uploads-op-links = Collegamenti condivisi

tools-uploads-op-reveal-link = Mostra il collegamento utilizzabile da chiunque lo possieda

tools-uploads-op-revoke-link = Revoca il collegamento e rimuovi la relativa copia

tools-uploads-field-request-id = ID della richiesta (facoltativo)

tools-uploads-field-label = Nome della destinazione

tools-uploads-field-backend = Protocollo di archiviazione

tools-uploads-field-base = URL di un bucket S3 o di una raccolta WebDAV esistente

tools-uploads-field-account = UUID dell’account autorizzato per questa origine

tools-uploads-field-username = Nome utente WebDAV o ID della chiave di accesso S3

tools-uploads-field-region = Regione S3 (solo per S3)

tools-uploads-field-allow-links = Consenti collegamenti S3 revocabili

tools-uploads-field-source = File locale

tools-uploads-field-key = Chiave relativa dell’oggetto

tools-uploads-field-sha256 = SHA-256 atteso (facoltativo)

tools-uploads-field-id = Identificatore

tools-uploads-field-destination = ID della destinazione

tools-uploads-field-expires-seconds = Validità in secondi (60–86400)

tools-uploads-no-items = Nessun record

tools-uploads-total = Byte di origine

tools-uploads-checkpoint = Byte disponibili per la ripresa

tools-uploads-verified = SHA-256 remoto verificato rileggendo l’oggetto

tools-uploads-original-kept = File locale conservato

tools-uploads-state = Stato

tools-uploads-expiry = Scadenza (secondi Unix in UTC)

tools-uploads-copy-url = URL di accesso privato

tools-uploads-upload = Upload

tools-uploads-queued = In coda

tools-uploads-running = In esecuzione

tools-uploads-paused = In pausa

tools-uploads-interrupted = Interrotto

tools-uploads-failed = Non riuscito

tools-uploads-abort-pending = Pulizia in sospeso

tools-uploads-cancelled = Annullato

tools-uploads-complete = Completato

tools-uploads-active = Attivo

tools-uploads-revoking = Revoca in corso

tools-uploads-revoked = Revocato

tools-uploads-preparing = In preparazione

tools-uploads-expired = Scaduto

tools-uploads-recovery-ambiguous = Controlla la chiave remota. Se la risposta a MOVE di WebDAV è andata persa, confermane l’esito rileggendo l’oggetto pubblicato. Se manca l’ID di un upload S3, controlla gli upload incompleti.

tools-uploads-recovery-auth = Autorizza l’account per questa origine e controlla i permessi di lettura e scrittura.

tools-uploads-recovery-busy = Esamina la fase e riprendila quando ci sono risorse disponibili.

tools-uploads-recovery-changed = La sorgente è cambiata oppure la rilettura dell’oggetto remoto ha restituito dati diversi. Controlla entrambe le copie e lo SHA-256 atteso.

tools-uploads-recovery-cleanup = Controlla l’oggetto temporaneo o la sessione multipart sul backend. Dopo la rimozione sul server, annulla di nuovo per verificare la pulizia.

tools-uploads-recovery-conflict = Esamina l’oggetto esistente e le fasi associate. Usa una chiave diversa per conservare entrambi i file.

tools-uploads-recovery-config = Controlla l’endpoint, l’account, la chiave relativa dell’oggetto, la regione e il riferimento SHA-256.

tools-uploads-recovery-limit = Scegli un file sorgente fino a 2 GiB oppure rimuovi i record conclusi prima di proseguire.

tools-uploads-recovery-links = I collegamenti revocabili richiedono un upload verificato e una destinazione S3 privata con questa opzione abilitata e con permessi di copia, lettura ed eliminazione.

tools-uploads-recovery-expiry = Il collegamento è inattivo o scaduto. Creane uno nuovo per consentire di nuovo l’accesso.

tools-uploads-recovery-local = Controlla che il percorso assoluto della sorgente indichi un file regolare leggibile.

tools-uploads-recovery-missing = Aggiorna le destinazioni, le fasi e i collegamenti del profilo.

tools-uploads-recovery-network = Controlla il server e riprendi la stessa fase dall’ultima ricevuta salvata su disco.

tools-uploads-recovery-quota = La destinazione ha rifiutato la dimensione, la quota o la frequenza delle richieste. Libera spazio o attendi, poi riprendi.

tools-uploads-recovery-storage = Conserva il profilo e controlla lo spazio locale disponibile, i permessi e la versione del database.

tools-uploads-recovery-redirect = Usa l’URL finale del backend e autorizza l’origine prima di riprendere.
