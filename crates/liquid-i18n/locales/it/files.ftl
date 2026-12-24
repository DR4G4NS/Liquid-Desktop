## Files. Missing translations use the English catalog.

tools-files-list = Trasferimenti di file

tools-files-start = Scarica un file tramite FTP, FTPS o SFTP

tools-files-status = Esamina l’operazione

tools-files-pause = Metti in pausa e scrivi su disco i dati in sospeso del file parziale

tools-files-resume = Riprendi dal punto di ripristino confermato

tools-files-restart = Ricomincia il file parziale da zero

tools-files-retire = Rimuovi il record e conserva i file

tools-files-capabilities = Verifica i protocolli disponibili

tools-files-username = Nome utente sul server (lascia vuoto per FTP anonimo)

tools-files-pin = Impronta SHA-256 della chiave del server SSH

tools-files-key = Chiave privata SSH locale (facoltativa)

tools-files-ca = Autorità di certificazione attendibile per FTPS (facoltativa)

tools-files-tls = Modalità FTPS (implicit o explicit)

tools-files-max = Numero massimo di byte per questo file

tools-files-job = { $id } · { $protocol } · { $state } · { $bytes } byte confermati

tools-files-queued = In coda

tools-files-running = Trasferimento in corso

tools-files-paused = In pausa

tools-files-interrupted = Interrotto

tools-files-failed = Richiede attenzione

tools-files-ready = In attesa di pubblicazione

tools-files-completed = Completato

tools-files-empty = Questo profilo non ha trasferimenti di file.

tools-files-platform-available = Pubblicazione sicura disponibile

tools-files-platform-pending = La pubblicazione deve ancora essere convalidata su questa piattaforma.

tools-files-verified = SHA-256 verificato rispetto al valore di riferimento

tools-files-calculated = SHA-256 calcolato localmente

tools-files-retired = Record rimosso

tools-files-partial = File parziale conservato su disco

tools-files-fix-input = Controlla il protocollo, il percorso assoluto, la modalità TLS e i campi di autorizzazione.

tools-files-fix-host-pin-required = Inserisci l’impronta SHA-256 della chiave host fornita dall’amministratore del server SSH.

tools-files-fix-login-required = Indica il nome utente e un account autorizzato oppure una chiave privata locale.

tools-files-fix-cleartext-credentials = Usa FTPS o SFTP per inviare una password al di fuori dell’interfaccia di loopback.

tools-files-fix-explicit-port = Specifica la porta di AUTH TLS nell’URL ftps://. Di solito è la porta 21.

tools-files-fix-backend-unavailable = Controlla la versione di curl installata nel sistema e l’elenco dei protocolli disponibili.

tools-files-fix-platform = La pubblicazione tramite handle di file deve ancora essere convalidata su questa piattaforma.

tools-files-fix-peer-identity = Verifica tramite un canale indipendente l’autorità di certificazione, il nome TLS o l’impronta della chiave host SSH.

tools-files-fix-tls = Controlla la porta FTPS, la modalità implicit o explicit e la catena dei certificati.

tools-files-fix-authentication = Controlla il nome utente, l’account o la chiave privata prima di riprovare.

tools-files-fix-not-found = Controlla il percorso del file remoto e i permessi dell’utente remoto.

tools-files-fix-resume-unsupported = Il server ha rifiutato la posizione di ripresa. Controlla il file parziale e ricomincia da zero.

tools-files-fix-identity-changed = Il file parziale o la sorgente è cambiata. Controlla il checksum prima di ricominciare.

tools-files-fix-restart-required = Controlla il file parziale e ricomincia da zero per ottenere il file completo.

tools-files-fix-sha256-mismatch = Il file ricevuto non corrisponde al riferimento SHA-256. Controlla la sorgente e l’hash prima di ricominciare.

tools-files-fix-output-exists = Conserva o sposta il file esistente. Alla ripresa viene ritentata la pubblicazione senza trasferire di nuovo i dati.

tools-files-fix-publication-ready = Riprendi per pubblicare il file già preparato su disco.

tools-files-fix-limit = Controlla la quota in byte e il numero di sessioni e operazioni di questo profilo.

tools-files-fix-storage = Controlla lo spazio libero, i permessi e l’integrità del registro del profilo.

tools-files-fix-profile-version = Aggiorna Liquid per aprire questa versione del registro del profilo.

tools-files-fix-rate-changed = Il limite di velocità è cambiato. Riprendi con il nuovo limite oppure ricomincia se l’operazione non ha un checksum di riferimento.

tools-files-fix-id-conflict = Usa un nuovo ID di richiesta per un insieme diverso di parametri.

tools-files-fix-active = Metti in pausa questa sessione prima di rimuovere il record dell’operazione.

tools-files-fix-job-missing = Controlla l’elenco dei trasferimenti di file di questo profilo.

tools-files-fix-paused = Esamina il punto di ripristino dell’operazione e riprendi quando vuoi procedere.

tools-files-fix-transport = Controlla la connessione e il server prima di riprendere dal punto di ripristino.
