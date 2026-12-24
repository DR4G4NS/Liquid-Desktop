## Resources. Missing translations use the English catalog.

resources-common-conflict = Un altro client ha modificato le risorse. Confronta i valori attuali e aggiorna la revisione prima di salvare. La bozza viene mantenuta. Codice: { $code }

resources-common-invalid-limits = Usa da 1 a 64 attività, flussi o processi di scrittura per volume e una velocità fino a 1 TiB/s oppure senza un limite proprio. Correggi i campi prima di salvare. Codice: { $code }

resources-common-invalid-quotas = Ogni quota logica deve essere compresa tra 65536 byte e 1 TiB. Ridurla conserva le prenotazioni e i file esistenti. Codice: { $code }

resources-common-quota-exceeded = Una quota logica impedisce questa operazione. Controlla l'utilizzo e le prenotazioni. Aumenta la quota o ritira esplicitamente dei record conservandone i file. Codice: { $code }

resources-common-revision = Revisione: { $value }

resources-common-active = Attività attive: { $value }

resources-common-global-streams = Flussi globali: { $value }

resources-common-host-streams = Flussi per host: { $value }

resources-common-writers = Processi di scrittura per volume: { $value }

resources-common-global-rate = Velocità globale: { $value }

resources-common-host-rate = Velocità per host: { $value }

resources-common-quota-revision = Revisione delle quote: { $value }

resources-common-job-json = JSON delle attività: { $value } B

resources-common-metadata = Metadati: { $value } B

resources-common-ledger = Registro di ripresa: { $value } B

resources-common-events = Eventi: { $value } B

resources-home-title = Impostazioni del profilo

resources-home-scope = Impostazioni condivise tra desktop e terminale. Le bozze vengono conservate durante la navigazione. Le modifiche entrano in vigore al salvataggio.

resources-home-draft = Bozza salvata: { $name }

resources-home-resume = Riprendi modifica

resources-home-discard = Scarta questa modifica locale

resources-home-transfer = Trasferimento

resources-home-defaults = Valori predefiniti globali r{ $revision } · { $mode } · massimo { $streams } flussi

resources-home-transfer-scope = Regole e cartella per i nuovi download. I download e i lotti già accettati mantengono le proprie opzioni.

resources-home-edit-defaults = Modifica valori predefiniti globali

resources-home-profiles = Profili di trasferimento

resources-home-profiles-summary = Profili salvati: { $count }. Configurazioni riutilizzabili che le code possono ereditare campo per campo.

resources-home-manage-profiles = Gestisci profili

resources-home-resources = Risorse

resources-home-limits = Limiti r{ $revision } · { $jobs } attività attive · { $streams } flussi globali · { $writers } processi di scrittura per volume

resources-home-resources-scope = Limiti per attività, flussi, processi di scrittura e velocità, oltre all'utilizzo logico dello spazio. Se riduci il numero di attività attive, i download in esecuzione proseguono e i successivi attendono.

resources-home-open-resources = Visualizza risorse condivise

resources-tui-options-per-field = Opzioni per campo

resources-tui-profile-limits = Limiti del profilo

resources-tui-mirrors = Mirror

resources-tui-transfer-policy = Regole di trasferimento

resources-tui-mode-keep-inherit-value = Modalità: keep/inherit/valore

resources-tui-streams-keep-inherit-1-64 = Flussi: keep/inherit/1..64

resources-tui-rate-keep-inherit-0 = Velocità: keep/inherit/0..

resources-tui-mode-inherit-value = Modalità: eredita/imposta valore

resources-tui-streams-inherit-1-64 = Flussi: inherit/1..64

resources-tui-rate-inherit-0 = Velocità: inherit/0..

resources-tui-empty = vuoto

resources-tui-supplied = fornito

resources-tui-waiting-for-confirmation = In attesa di conferma...

resources-tui-prepare-ctrl-g-previews = [ Prepara · Ctrl+G per l'anteprima ]

resources-tui-apply-list-empty-clears = [ Applica elenco · Lascia vuoto per cancellare ]

resources-tui-apply = [ Applica ]

resources-tui-refresh-revision-keep-fields = [ Aggiorna revisione e conserva i campi ]

resources-tui-discard-edits-reload-observed = [ Scarta le modifiche e ricarica i valori consultati ]

resources-tui-up-down-tab-choose-enter-open = Su/Giù/Tab Scegli Invio Apri

resources-tui-transfer-defaults = Valori predefiniti dei trasferimenti

resources-tui-new-downloads-accepted-jobs-keep-their-options = Nuovi download. Le attività già accettate mantengono le proprie opzioni.

resources-tui-transfer-profiles = Profili di trasferimento

resources-tui-reusable-recipes-selected-by-queues = Configurazioni riutilizzabili selezionate dalle code.

resources-tui-resources = Risorse

resources-tui-shared-limits-and-observed-logical-usage = Limiti condivisi e utilizzo logico rilevato.

resources-tui-shared-daemon-settings = Impostazioni condivise del demone

resources-tui-individual-metadata-limits = Limiti individuali dei metadati

resources-tui-incompatible-limits-use-the-same-version = Limiti incompatibili. Usa la stessa versione.

resources-tui-per-item-technical-limits-read-only-here = Limiti tecnici per elemento, in sola lettura in questa schermata.

resources-tui-global-byte-quotas-and-reservations-apply-per = Le quote globali in byte e le prenotazioni si applicano a ciascun gruppo di archiviazione, separatamente da questi limiti.

resources-tui-storage-quotas = Quote di archiviazione

resources-tui-quota-revision = Revisione delle quote

resources-tui-over-quota = | QUOTA SUPERATA

resources-tui-used-reserved-committed-quota-in-logical-bytes = Utilizzati + prenotati = impegnati / quota, in byte logici.

resources-tui-lowering-quotas-preserves-reservations-and-active-downloads = Ridurre le quote conserva le prenotazioni e i download attivi. Nuove ammissioni e richieste di spazio aggiuntivo possono restare in attesa o essere rifiutate.

resources-tui-new-acceptance-pre-reserves-up-to-540672 = Ogni nuova ammissione prenota in anticipo fino a 540672 B di JSON e 65536 B di metadati. Una quota ridotta può impedirla.

resources-tui-events-are-pruned-by-bytes-and-a = La conservazione degli eventi è limitata dai byte e da una finestra di 1024 eventi, senza prenotazione persistente.

resources-tui-retire-records-to-free-metadata-or-raise = Ritira dei record per liberare spazio per i metadati oppure aumenta la quota. Liquid non elimina automaticamente i file.

resources-tui-observed-logical-use = Utilizzo logico rilevato

resources-tui-current-observation = Misurazione attuale

resources-tui-last-observation-refresh = Ultima misurazione · Aggiorna

resources-tui-no-observation-connect-to-the-daemon = Nessuna misurazione · Collegati al demone

resources-tui-invalid-counters-refresh-the-connection = Contatori non validi · Aggiorna la connessione

resources-tui-accounting-revision = Revisione del conteggio

resources-tui-other-metadata = Altri metadati

resources-tui-retained-jobs = Attività conservate

resources-tui-anchors = Ancoraggi

resources-tui-accepted-requests = Richieste accettate

resources-tui-retired-jobs = Attività ritirate dalla cronologia

resources-tui-ledger-blocks = Blocchi del registro di ripresa

resources-tui-ledger-generations = Generazioni del registro di ripresa

resources-tui-event-count = Numero di eventi

resources-tui-text-utf-8-integer-8-logical-b = TEXT: UTF-8 · INTEGER: 8 B logici.

resources-tui-observed-logical-counts-quotas-and-reservations-are = Conteggi logici rilevati. Le quote e le prenotazioni si applicano a ogni gruppo di archiviazione.

resources-tui-not-disk-size-db-wal-indexes-backups = Il conteggio esclude dimensioni su disco, database/WAL, indici, backup e RSS.

resources-tui-downloaded-file-payload-bytes-are-outside-these = I byte dei contenuti dei file scaricati sono esclusi da questi conteggi.

resources-tui-revision-refreshed-four-fields-kept = Revisione aggiornata. I quattro campi sono stati mantenuti.

resources-tui-wait-for-resource-confirmation-fields-are-kept = Attendi la conferma delle risorse. I campi vengono mantenuti.

resources-tui-refresh-the-daemon-observation-before-applying = Aggiorna la misurazione del demone prima di applicare.

resources-tui-quotas-changed-compare-and-refresh-the-revision = Le quote sono cambiate. Confronta i valori e aggiorna la revisione. La bozza viene mantenuta.

resources-tui-use-whole-bytes-from-65536-to-1099511627776 = Usa quantità intere da 65536 a 1099511627776 byte per gruppo di archiviazione.

resources-tui-refresh-revision = [ Aggiorna revisione ]

resources-tui-discard-edit = [ Scarta modifica ]

resources-tui-compare-baseline-current-edited = [ Confronta valori iniziali/attuali/modificati ]

resources-tui-lowering-preserves-credit-no-file-deletion = La riduzione conserva il credito prenotato e non elimina file.

resources-tui-events-b = Eventi (B)

resources-tui-field-mode = Modalità

resources-tui-field-stream-ceiling = Limite dei flussi

resources-tui-field-bytes-per-second = Byte/s (0: senza limite)

resources-tui-field-link-1 = Collegamento 1

resources-tui-field-link-2 = Collegamento 2

resources-tui-field-link-3 = Collegamento 3

resources-tui-field-link-4 = Collegamento 4

resources-tui-field-active-jobs = Attività attive

resources-tui-field-global-streams = Flussi globali

resources-tui-field-host-streams = Flussi per host

resources-tui-field-volume-writers = Processi di scrittura per volume

resources-tui-field-global-rate = Byte/s globali (0: senza limite)

resources-tui-field-host-rate = Byte/s per host (0: senza limite)

resources-tui-field-value = { $label }: { $value }

resources-tui-current-value = Attuale: { $value }

resources-tui-edited-value = Modificato: { $value }

resources-tui-labelled-value = { $label }: { $value }

resources-tui-na = N/D

resources-tui-bytes = { $value } B

resources-tui-count-limit = { $label }: { $count } / { $limit }

resources-tui-metadata-http-url = URL HTTP

resources-tui-metadata-strong-etag = ETag forte

resources-tui-metadata-execution-base = JSON di base per l'esecuzione

resources-tui-metadata-legacy-record = Record privato precedente

resources-tui-metadata-transition-growth = Crescita durante la transizione

resources-tui-metadata-private-page = Pagina privata

resources-tui-metadata-public-job = DTO pubblico dell'attività

resources-tui-metadata-diagnostic-text = Testo diagnostico

resources-tui-metadata-diagnostic-code = Codice diagnostico

resources-tui-metadata-metric-reason = Motivo della metrica

resources-tui-pool-job-json = JSON delle attività

resources-tui-pool-metadata = Metadati

resources-tui-pool-ledger = Registro di ripresa

resources-tui-pool-events = Eventi

resources-tui-pool-commitment = { $label }: { $used } + { $reserved } = { $committed } / { $quota } B { $over }

resources-tui-active-reservations-count = Prenotazioni attive: { $active } · Ammissioni in attesa: { $pending }

resources-tui-legacy-reservations-count = Transizioni precedenti: { $transitions } · Prenotazioni d'intento precedenti: { $intents }

resources-tui-quota-caption = Quote · Bozza r{ $revision } / { $observed }
    F2 Utilizzo | F3 Limiti

resources-tui-quota-baseline-current = Iniziale: { $base } | Attuale: { $current }

resources-tui-quota-job-json = JSON delle attività (B)

resources-tui-quota-metadata = Metadati (B)

resources-tui-quota-ledger = Registro di ripresa (B)

resources-tui-quotas-saved = Quote di archiviazione salvate.

resources-tui-unexpected-quota-ack = Conferma inattesa delle quote di archiviazione. Aggiorna la revisione e controlla i valori prima di applicarli di nuovo. La bozza viene mantenuta.

resources-gui-accepted-requests-2 = Richieste accettate

resources-gui-active-jobs-1-64 = Attività attive (1–64)

resources-gui-apply-quotas = Applica quote

resources-gui-back-keep-draft = Indietro, mantieni la bozza

resources-gui-back-keep-drafts = Indietro, mantieni le bozze

resources-gui-ctrl-enter-applies-quotas-tab-moves-through-four-fields = Ctrl+Invio applica le quote. Usa Tab per spostarti fra i quattro campi, il confronto e le azioni. Esc mantiene entrambe le bozze.

resources-gui-ctrl-enter-saves-resources-tab-moves-through-the-six = Ctrl+Invio salva le risorse. Usa Tab per spostarti fra i sei campi e le azioni. Esc mantiene la bozza.

resources-gui-diagnostic-code = Codice diagnostico

resources-gui-diagnostic-text = Testo diagnostico

resources-gui-discard-edit = Scarta modifica

resources-gui-discard-edit-load-current-values = Scarta la modifica e carica i valori attuali

resources-gui-download-limits = Limiti di download

resources-gui-edit-discarded-all-six-fields-now-show-the-current = Modifica scartata. I sei campi ora mostrano i limiti attuali. Non è stata applicata alcuna modifica.

resources-gui-events-b = Eventi (B)

resources-gui-execution-base-json = JSON di base per l'esecuzione

resources-gui-four-logical-byte-quotas-from-65536-b-to-1 = Quattro quote in byte logici, da 65536 B a 1 TiB. Ridurre una quota conserva il credito prenotato e i download attivi. Nuove ammissioni e richieste di spazio aggiuntivo possono restare in attesa o essere rifiutate. Ritirare dei record libera spazio per i metadati conservando i file. Una nuova ammissione prenota in anticipo fino a 540672 B di JSON e 65536 B di metadati. Una quota ridotta può impedirla. La conservazione degli eventi è limitata dai byte e da una finestra di 1024 eventi, senza prenotazione persistente. Queste quote non misurano lo spazio fisico libero né la memoria RSS.

resources-gui-global-speed-bytes-s-empty-or-0-for-no = Velocità globale (byte/s · vuoto o 0 per rimuovere il limite)

resources-gui-global-streams-1-64 = Flussi globali (1–64)

resources-gui-http-url = URL HTTP

resources-gui-individual-metadata-limits = Limiti individuali dei metadati

resources-gui-job-anchors-2 = Ancoraggi delle attività

resources-gui-job-and-anchor-json = JSON di attività e ancoraggi

resources-gui-ledger-blocks = Blocchi del registro di ripresa

resources-gui-ledger-generations = Generazioni del registro di ripresa

resources-gui-legacy-private-record = Record privato precedente

resources-gui-limits-changed-in-another-client-compare-current-values-and = Un altro client ha modificato i limiti. Confronta i valori attuali e aggiorna la revisione. La bozza viene mantenuta.

resources-gui-limits-saved-for-all-downloads-in-this-profile = Limiti salvati per tutti i download di questo profilo.

resources-gui-live-limits-for-all-downloads-in-this-profile-when = Limiti in vigore per tutti i download di questo profilo. Se riduci il numero di attività attive, i download in esecuzione proseguono e i successivi attendono. Le velocità conteggiano i byte dei file ed escludono TLS/TCP.

resources-gui-logical-profile-bytes-text-counts-its-original-utf-8 = Byte logici del profilo: TEXT conta i byte UTF-8 originali e ogni INTEGER non nullo conta 8 byte. Il JSON include gli ancoraggi dei record ritirati. Il registro di ripresa include le generazioni precedenti conservate. Il totale esclude spazio fisico di SQLite, indici, WAL, backup, file scaricati e memoria/RSS. Le quote logiche e le prenotazioni si applicano a ogni gruppo di archiviazione. Vedi Quote di archiviazione.

resources-gui-logical-profile-storage-usage = Utilizzo dello spazio logico del profilo

resources-gui-logical-total = Totale logico

resources-gui-metric-reason = Motivo della metrica

resources-gui-n-a = N/D

resources-gui-no-daemon-observation-yet-connect-the-profile-to-read = Nessuna misurazione del demone. Collega il profilo per leggere l'utilizzo dello spazio.

resources-gui-no-own-cap = senza limite proprio

resources-gui-no-valid-storage-observation-yet-the-daemon-will-be = Nessuna misurazione valida dello spazio. Il demone verrà interrogato di nuovo.

resources-gui-other-metadata = Altri metadati

resources-gui-private-page = Pagina privata

resources-gui-public-job-dto = DTO pubblico dell'attività

resources-gui-quotas-changed-in-another-client-compare-current-values-and = Un altro client ha modificato le quote. Confronta i valori attuali e aggiorna la revisione. I campi vengono mantenuti.

resources-gui-read-only-individual-technical-limits-for-this-version-these = Limiti tecnici individuali di questa versione, in sola lettura. I quattro gruppi di archiviazione hanno quote globali distinte. Puoi consultare e modificare le quote globali e le prenotazioni in Quote di archiviazione.

resources-gui-reconnected-inspect-current-quotas-and-refresh-revision-before-retrying = Connessione ristabilita. Controlla le quote attuali e aggiorna la revisione prima di riprovare. I campi vengono mantenuti.

resources-gui-reconnected-review-current-values-and-refresh-the-revision-before = Connessione ristabilita. Controlla i valori attuali e aggiorna la revisione prima di salvare di nuovo. I campi vengono mantenuti.

resources-gui-refresh-revision-keep-fields = Aggiorna revisione mantenendo i campi

resources-gui-resources = Risorse

resources-gui-resume-ledger = Registro di ripresa

resources-gui-retained-events = Eventi conservati

resources-gui-retained-records-2 = Record conservati

resources-gui-retired-records = Record ritirati dalla cronologia

resources-gui-revision-refreshed-edited-fields-are-kept-no-changes-were = Revisione aggiornata. I campi modificati sono stati mantenuti e non è stata applicata alcuna modifica. Controlla i valori e salva quando vuoi.

resources-gui-revision-refreshed-four-fields-are-kept = Revisione aggiornata. I quattro campi sono stati mantenuti.

resources-gui-shared-resources = Risorse condivise

resources-gui-speed-per-host-bytes-s-empty-or-0-for = Velocità per host (byte/s · vuoto o 0 per rimuovere il limite)

resources-gui-storage-observation-is-inconsistent-values-are-unavailable-reconnect-the = La misurazione dello spazio è incoerente e i valori non sono disponibili. Ricollega il profilo per leggerla di nuovo.

resources-gui-storage-quotas = Quote di archiviazione

resources-gui-storage-quotas-saved-for-this-profile = Quote di archiviazione salvate per questo profilo.

resources-gui-storage-usage = Utilizzo dello spazio

resources-gui-storage-usage-is-read-only-tab-moves-through-panes = L'utilizzo dello spazio è in sola lettura. Usa Tab per spostarti fra i pannelli e il comando Indietro. Esc mantiene la bozza dei limiti.

resources-gui-streams-per-host-1-64 = Flussi per host (1–64)

resources-gui-the-revision-changed-fields-are-kept-refreshing-the-revision = La revisione è cambiata. I campi vengono mantenuti. Aggiornare la revisione non applica la bozza.

resources-gui-transition-growth = Crescita durante la transizione

resources-gui-use-whole-bytes-from-65536-to-1099511627776-per-pool = Usa quantità intere da 65536 a 1099511627776 byte per gruppo di archiviazione.

resources-gui-used-reserved-committed-quota-logical-bytes = Utilizzati + prenotati = impegnati / quota (byte logici)

resources-gui-view-download-limits-keep-fields = Visualizza limiti di download mantenendo i campi

resources-gui-view-logical-storage-usage-keep-fields = Visualizza utilizzo logico dello spazio mantenendo i campi

resources-gui-view-storage-quotas-keep-both-drafts = Visualizza quote di archiviazione mantenendo entrambe le bozze

resources-gui-waiting-for-resource-confirmation-you-can-view-the-panes = In attesa della conferma delle risorse. Puoi consultare i pannelli. Entrambe le bozze vengono mantenute.

resources-gui-writers-per-volume-1-64 = Processi di scrittura per volume (1–64)

resources-gui-byte-value = { $value } B

resources-gui-commitment = { $used } + { $reserved } = { $committed } / { $quota } B

resources-gui-commitment-over = { $used } + { $reserved } = { $committed } / { $quota } B · QUOTA SUPERATA

resources-gui-count-capacity = Limiti di conteggio attuali: { $records } record conservati · { $anchors } ancoraggi di attività · { $requests } richieste accettate. Gli ancoraggi includono i record ritirati. Desktop e terminale condividono questi limiti per profilo.

resources-gui-count-value = { $value } / { $maximum }

resources-gui-current-limits = Revisione attuale r{ $revision }: { $summary }

resources-gui-draft-revision-value = Revisione della bozza r{ $revision }

resources-gui-invalid-limits-help = Usa numeri interi: da 1 a 64 attività, flussi o processi di scrittura per volume e velocità fino a 1 TiB/s in byte/s. Lascia vuoto o inserisci 0 per rimuovere un limite di velocità.

resources-gui-job-json = JSON delle attività

resources-gui-job-json-bytes = JSON delle attività (B)

resources-gui-labelled-value = { $label }: { $value }

resources-gui-last-limits = Ultimi limiti conosciuti r{ $revision }: { $summary }

resources-gui-ledger-bytes = Registro di ripresa (B)

resources-gui-limits-reply-mismatch = La risposta non corrisponde alla revisione e ai sei valori inviati. L'applicazione delle modifiche non è confermata. Controlla i valori attuali e mantieni la bozza.

resources-gui-limits-summary = Attive: { $active } · Flussi globali: { $global } · Flussi/host: { $host } · Processi di scrittura/volume: { $writers } · Velocità globale in byte/s: { $global-rate } · Velocità/host in byte/s: { $host-rate }

resources-gui-metadata-bytes = Metadati (B)

resources-gui-observation-failed = Impossibile aggiornare lo stato del demone: { $error }. L'ultima misurazione viene mantenuta e verrà richiesta di nuovo. La bozza dei limiti è conservata.

resources-gui-quota-comparison = Iniziale: { $baseline } · Attuale: { $current }

resources-gui-quota-reply-mismatch = La risposta non corrisponde alla revisione e alle quattro quote inviate. L'applicazione delle modifiche non è confermata. Controlla le quote attuali e mantieni la bozza.

resources-gui-quota-revisions = Bozza delle quote r{ $draft } · Rilevazione { $current }

resources-gui-reservation-counts = Prenotazioni attive: { $active } · Ammissioni in attesa: { $pending } · Transizioni precedenti: { $transitions } · Prenotazioni d'intento precedenti: { $intents }

resources-gui-revision-value = r{ $revision }

resources-gui-save-resources = Salva risorse

resources-gui-storage-status-current = Misurazione dello spazio r{ $revision } · aggiornata con lo stato del demone.

resources-gui-storage-status-offline = Misurazione dello spazio r{ $revision } · offline, l'ultima misurazione conosciuta può essere obsoleta.

resources-gui-storage-status-stale = Misurazione dello spazio r{ $revision } · stato attuale non disponibile, l'ultima misurazione conosciuta può essere obsoleta.

resources-gui-strong-etag = ETag forte

resources-gui-waiting-for-confirmation = In attesa della conferma…

resources-home-observation-current = Misurazione attuale del demone. I riepiloghi seguenti fanno parte della stessa misurazione.

resources-home-observation-last-known = Ultima misurazione valida conosciuta. Non è stata aggiornata e può essere obsoleta. Le bozze vengono mantenute.

resources-home-observation-unavailable = Nessuna misurazione valida del demone. Collega il profilo per leggere i riepiloghi delle impostazioni.

resources-home-observation-value-unavailable = Nessuna misurazione valida

pc-gui-group = Controlla tutti i download di questo profilo

pc-gui-schedule-review = La pianificazione richiede una verifica e i nuovi avvii sono bloccati. Controlla o disattiva la pianificazione. Le attività attive mantengono lo stato attuale.

pc-gui-review-schedule = Controlla pianificazione

pc-gui-pause-label = Metti in pausa questo profilo e attendi le scritture in sospeso

pc-gui-continue-label = Continua solo le attività messe in pausa da questo profilo

pc-gui-refresh = Aggiorna stato

pc-gui-scope = Ambito

pc-gui-scope-detail = La pausa impedisce nuove esecuzioni e attende che le attività attive completino le scritture in sospeso. Continua mantiene in coda le attività salvate e rispetta le pause individuali. I download privi di ripresa sicura non vengono riavviati.

pc-gui-unknown-guidance = Aggiorna per verificare la stessa richiesta. Interrompere il monitoraggio non annulla l'operazione del demone.

pc-gui-discard = Interrompi monitoraggio

pc-gui-unobserved = Profilo: in attesa di una rilevazione

pc-gui-profile-state = Profilo: { $phase }

pc-gui-last-known = { $status } · ultimo stato conosciuto

pc-gui-receipt = { $action }: { $phase } · Richiesta { $request } · Revisione attesa { $revision }

pc-gui-cohort = Revisione { $revision } · Incluse { $included } · In attesa { $pending } · In pausa { $paused } · Ignorate { $skipped } · Riprese { $continued }

appearance-title = Aspetto
appearance-compact = Elenco compatto
appearance-confirm-exit = Chiedi conferma se ci sono trasferimenti attivi
appearance-on = Sì
appearance-off = No
appearance-saving = Salvataggio…
appearance-failed = Impossibile salvare. Controlla la connessione al servizio e riprova.
appearance-close-remember = Ricorda e chiudi
appearance-close-title = Chiudere Liquid?
appearance-close-info = I trasferimenti continueranno in background. Riapri questo profilo per consultarli.
appearance-close-now = Chiudi il client
appearance-stay = Indietro
appearance-hint = Queste impostazioni sono condivise tra desktop e terminale per questo profilo.

activity-title = Trasferimenti attivi
activity-open = Apri una categoria per vedere le attività.
activity-tools = F10 apre gli strumenti
activity-count = { $group } · { $count }
activity-recent = Trasferimenti recenti
activity-history-error = Cronologia caricata solo in parte.
activity-all = Mostra tutto
activity-technical = Dettagli tecnici
activity-selected-files = File selezionati
