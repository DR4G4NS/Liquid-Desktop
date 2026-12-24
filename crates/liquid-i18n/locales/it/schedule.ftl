## Schedule. Missing translations use the English catalog.

schedule-enabled = Abilitato

schedule-disabled = Disabilitato

schedule-not-set = Non configurato

schedule-yes = Sì

schedule-no = No

schedule-day-mon = Lunedì

schedule-day-tue = Martedì

schedule-day-wed = Mercoledì

schedule-day-thu = Giovedì

schedule-day-fri = Venerdì

schedule-day-sat = Sabato

schedule-day-sun = Domenica

schedule-result-idle = Nessuna azione in sospeso

schedule-result-saved = Salvato senza attivare

schedule-result-disabled = Disabilitato

schedule-result-removed = Rimosso

schedule-result-paused = Pausa automatica completata

schedule-result-continued = Continuazione automatica completata

schedule-result-skipped-manual = Pausa manuale conservata

schedule-result-waiting-barrier = In attesa delle scritture in sospeso

schedule-result-deferred-quota = Continuazione in attesa di quota

schedule-result-manual-override = Controllo manuale fino alla prossima transizione

schedule-result-clock-behind = Orologio indietro rispetto all'ultima transizione confermata

schedule-result-needs-review = Verifica necessaria prima di ammettere nuovi download

schedule-month-jan = gennaio

schedule-month-feb = febbraio

schedule-month-mar = marzo

schedule-month-apr = aprile

schedule-month-may = maggio

schedule-month-jun = giugno

schedule-month-jul = luglio

schedule-month-aug = agosto

schedule-month-sep = settembre

schedule-month-oct = ottobre

schedule-month-nov = novembre

schedule-month-dec = dicembre

schedule-date = { $day } { $month } { $year }, { $clock }

schedule-date-utc = { $date } UTC

schedule-date-transition = { $local } ({ $offset } · UTC { $utc })

schedule-date-unavailable = Data non disponibile

schedule-problem-conflict = Un altro client ha modificato la pianificazione. Aggiorna lo stato e adotta esplicitamente la revisione prima di inviare di nuovo. Codice: { $code }.

schedule-problem-stale = Questa anteprima non è più attuale. Aggiornala e controlla l'effetto prima di attivare. Codice: { $code }.

schedule-problem-indeterminate = Impossibile confermare il risultato. Conserva l'identificatore della richiesta e consulta lo stato prima di valutare se ripetere l'operazione. Codice: { $code }.

schedule-problem-owner-limit = Questa pausa supera il numero di attività che può controllare. Riduci il numero delle attività attive e verifica di nuovo. Codice: { $code }.

schedule-problem-not-configured = Nessuna pianificazione salvata. Salva prima una finestra disattivata e controlla l'anteprima prima di attivarla. Codice: { $code }.

schedule-problem-quota = Il credito della quota metadati non basta per questa operazione. Consulta Risorse o ritira i record di cui non hai più bisogno, quindi aggiorna lo stato. Codice: { $code }.

schedule-problem-origin = L'identificatore appartiene al controllo automatico. Usa un nuovo identificatore per una nuova azione manuale. Codice: { $code }.

schedule-problem-input = I dati della pianificazione non sono validi. Controlla i giorni, i due orari distinti e il fuso IANA. Mantieni la bozza. Codice: { $code }.

schedule-problem-calendar = Impossibile calcolare una finestra nell'intervallo di calendario supportato. Controlla data e fuso e richiedi una nuova anteprima. Codice: { $code }.

schedule-problem-invalid-view = Lo stato ricevuto non è valido. L'ultima vista valida viene conservata. Aggiornala prima di agire. Codice: { $code }.

schedule-problem-zone = Il fuso IANA manca nei dati di fuso della versione del demone. Controlla il nome esatto e richiedi un'altra anteprima. Codice: { $code }.

schedule-problem-technical = Errore tecnico senza una traduzione specifica ({ $code }). Controlla la diagnostica dell'operazione e aggiornane lo stato prima di ripeterla.

schedule-gui-activation-requirements = Salva prima questa configurazione senza attivarla. Per attivarla servono la stessa configurazione, un'anteprima attuale e le revisioni rilevate della pianificazione e del profilo.

schedule-gui-back = Torna alla pianificazione

schedule-gui-disable = Disattiva pianificazione

schedule-gui-disabled-description = Pianificazione salvata e disattivata.

schedule-gui-discard-tracking = Interrompi monitoraggio locale

schedule-gui-draft-only = Nessuna pianificazione salvata. Questi campi costituiscono una bozza locale.

schedule-gui-edge-close = Chiudi finestra

schedule-gui-edge-open = Apri finestra

schedule-gui-editor-policy = Una finestra settimanale per profilo. Se un orario non esiste, l'intera finestra viene saltata. Se si ripete, viene scelta la prima occorrenza. Dopo la sospensione viene riconciliata solo la transizione più recente.

schedule-gui-enable = Attiva pianificazione

schedule-gui-enabled-description = Pianificazione attivata nel demone.

schedule-gui-end-label = Fine · HH:MM

schedule-gui-field-days-error = Seleziona almeno un giorno di inizio.

schedule-gui-field-end-error = Fine: usa un orario HH:MM diverso dall'inizio. Un orario precedente chiude la finestra il giorno seguente.

schedule-gui-field-start-error = Inizio: usa HH:MM tra 00:00 e 23:59.

schedule-gui-field-zone-error = Fuso: inserisci un nome IANA in ASCII fino a 64 byte, ad esempio America/Mexico_City.

schedule-gui-last-known = Ultimo stato conosciuto. Aggiorna i dati del demone prima di agire.

schedule-gui-notice-confirmed = Ricevuta dell'operazione confermata. Controlla il risultato della pianificazione. La pausa potrebbe ancora essere in attesa delle scritture.

schedule-gui-notice-discarded = Monitoraggio locale interrotto. L'operazione del demone non è stata annullata né ripetuta.

schedule-gui-notice-refreshed = Stato e revisione aggiornati. La bozza viene mantenuta.

schedule-gui-operation-scope = Il salvataggio disattiva la pianificazione. Disattivarla o rimuoverla non riprende il profilo. Le attività trattenute in coda e le pause individuali vengono conservate. Il demone prosegue dopo la chiusura del client. Non riattiva il computer né esegue azioni quando è arrestato.

schedule-gui-overnight = Termina il giorno successivo al giorno di inizio selezionato.

schedule-gui-owns-pause = Questa pianificazione ha acquisito la pausa. Può riprendere solo le attività che ha sospeso e che ammettono la ripresa.

schedule-gui-preview-action = Anteprima · nessun effetto

schedule-gui-preview-closed-effect = Se attivata ora, blocca i nuovi avvii e richiede la pausa dei trasferimenti se il profilo era aperto. Le pause manuali vengono mantenute e le scritture e le pubblicazioni devono terminare.

schedule-gui-preview-expired = L'anteprima è scaduta o lo stato è cambiato. Aggiorna l'anteprima prima di attivare.

schedule-gui-preview-open-effect = Se attivata ora, può riprendere solo una pausa acquisita da questa pianificazione. Una pausa manuale non verrà ripresa.

schedule-gui-preview-pending = L'anteprima appare quando il demone restituisce il calendario. Consultarla non attiva la pianificazione.

schedule-gui-preview-title = Anteprima della pianificazione

schedule-gui-refresh-preview = Aggiorna anteprima

schedule-gui-refresh-state = Aggiorna stato e revisione · F5

schedule-gui-remove = Rimuovi pianificazione

schedule-gui-save = Salva senza attivare

schedule-gui-stale-revision = Un altro client ha modificato la pianificazione. Aggiorna la revisione. I campi modificati vengono mantenuti.

schedule-gui-start-days = Giorni di inizio

schedule-gui-start-label = Inizio · HH:MM

schedule-gui-title = Pianificazione settimanale del profilo

schedule-gui-unknown-help = Consulta la ricevuta della stessa richiesta. Interrompere il monitoraggio non annulla né ripete gli effetti sul demone.

schedule-gui-unobserved = Pianificazione non ancora consultata.

schedule-gui-waiting-response = In attesa della risposta. La bozza viene mantenuta.

schedule-gui-zone-label = Fuso IANA · esplicito

schedule-gui-field-aria = { $label } · Esempio: { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = Dettaglio tecnico, eventualmente abbreviato: { $details }

schedule-gui-manual-until = Controllo manuale fino a { $until }

schedule-gui-last-transition = Ultima transizione registrata: { $time }

schedule-gui-preview-meta = IANA { $version } · UTC e scostamento espliciti · Calcolato il { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day }: selezionato

schedule-gui-day-unselected = { $day }: non selezionato

schedule-gui-omitted = { $count ->
        [0] Nessuna finestra saltata per un orario locale inesistente nel periodo.
        [one] Una finestra saltata per un orario locale inesistente nel periodo.
       *[other] { $count } finestre saltate per un orario locale inesistente nel periodo.
    }

schedule-gui-phase-awaiting-ack = In attesa della conferma di ricezione

schedule-gui-phase-awaiting-barrier = In attesa della persistenza delle scritture

schedule-gui-phase-settled = Stato confermato

schedule-gui-phase-rejected = Richiesta rifiutata

schedule-gui-phase-indeterminate = Esito non confermato. Esamina lo stato attuale.

schedule-gui-phase-reconciled = Stato consultato. Non dimostra l'ammissione originale.

schedule-gui-error-preview-changed = La pianificazione o il profilo è cambiato. Aggiorna lo stato e l'anteprima. La bozza viene mantenuta.

schedule-gui-error-read-timed-out = Il termine per la lettura è scaduto. Aggiorna esplicitamente. La bozza viene mantenuta.

schedule-tui-refreshed-conflict = Modifica conservata. Confronta le revisioni e scegli Usa la revisione attuale prima di una nuova intenzione. Richiedi un'altra anteprima.

schedule-tui-refreshed = Stato aggiornato. Modifica locale conservata.

schedule-tui-read-expired = Il termine per la lettura è scaduto. F5 consulta di nuovo. La bozza e l'intenzione in sospeso vengono mantenute.

schedule-tui-preview-unconfirmed = Anteprima non confermata. Conserva la modifica e richiedi di nuovo l'anteprima.

schedule-tui-preview-mismatch = La modifica è cambiata o la risposta non corrisponde alla richiesta. Richiedi un'altra anteprima.

schedule-tui-conflict-guidance = F5 conserva la modifica. Confronta le revisioni e scegli Usa la revisione attuale prima di salvare di nuovo.

schedule-tui-receipt-confirmed = Ricevuta confermata. Salvare, disattivare e rimuovere non riprendono mai il profilo.

schedule-tui-preview-blocked = Aggiorna e riconcilia l'operazione in sospeso prima di una nuova anteprima.

schedule-tui-complete-editor = Salva una finestra disattivata o completa prima i campi dell'editor.

schedule-tui-profile-observation-required = È necessaria una rilevazione valida del controllo del profilo.

schedule-tui-requesting-preview = Richiesta di anteprima al demone. Non verrà salvato o attivato nulla.

schedule-tui-mutation-blocked = Aggiorna o esamina la ricevuta in sospeso. L'intenzione non verrà ripetuta.

schedule-tui-enable-stale = È possibile attivare solo la finestra salvata con un'anteprima aggiornata e una revisione del profilo invariata. Richiedi un'altra anteprima.

schedule-tui-paste-invalid = Incolla una singola riga entro il limite di questo campo.

schedule-tui-discard-prefix = Intenzione locale scartata:

schedule-tui-discard-effect = L'effetto sul demone non è stato ripetuto né annullato.

schedule-tui-rebased = Base aggiornata. Campi conservati. Controlla prima di salvare.

schedule-tui-field-limit = È stato raggiunto il limite del campo. Nessun dato inserito è stato troncato.

schedule-tui-action-edit = Modifica finestra settimanale

schedule-tui-action-preview-saved = Anteprima della finestra salvata

schedule-tui-action-disable = Disattiva senza riprendere

schedule-tui-action-review-enable = Esamina attivazione

schedule-tui-action-remove = Rimuovi configurazione

schedule-tui-action-refresh = Aggiorna stato/ricevuta

schedule-tui-action-back = Indietro

schedule-tui-action-create = Crea o riprendi la bozza locale

schedule-tui-action-enable = Attiva la finestra attuale

schedule-tui-action-preview-back = Indietro, conserva le modifiche

schedule-tui-action-preview-refresh = Aggiorna anteprima

schedule-tui-action-remove-confirm = Rimuovi mantenendo lo stato del profilo

schedule-tui-action-remove-keep = Mantieni configurazione

schedule-tui-action-discard-tracking = Scarta intenzione locale

schedule-tui-request-preview = Richiedi un'anteprima.

schedule-tui-remove-explanation = Rimuovere questa pianificazione non apre le ammissioni né modifica attività o file.

schedule-tui-unavailable = Pianificazione non disponibile. F5 consulta lo stato.

schedule-tui-stale = Ultima rilevazione. Aggiorna prima di apportare modifiche.

schedule-tui-reading = Lettura di stato/ricevuta…

schedule-tui-preview-computing = Il demone sta calcolando l'anteprima…

schedule-tui-cannot-enable = Impossibile attivare. Salva la finestra o aggiorna l'anteprima e la revisione per il CAS.

schedule-tui-help-days = Sinistra/Destra Giorno Spazio Seleziona/deseleziona Tab Campo
    Esc Mantieni F5 Stato

schedule-tui-help-edit = Tab Campo/Azione Invio Scegli
    Esc Mantieni F5 Stato Ctrl+U Cancella

schedule-tui-help-actions = Tab Azione Invio Scegli Esc Indietro
    F5 Stato PageUp/PageDown Informazioni

schedule-tui-editing = In modifica

schedule-tui-current = attuale

schedule-tui-policies = Salvare disattiva senza riprendere. Orario inesistente: salta la finestra. Ripetuto: usa la prima occorrenza. Dopo la sospensione: riconcilia l'ultima transizione.

schedule-cli-overnight = Termina il giorno seguente

schedule-cli-empty = Crea una finestra settimanale per questo profilo.

schedule-cli-admission-blocked = Ammissione bloccata dalla pianificazione. Controllala o disattivala. Il controllo manuale del profilo può restare disponibile.

schedule-cli-preview-readonly = Anteprima. Non attiva né salva.

schedule-cli-preview-current-open = Ora: potrebbe riprendere solo una pausa acquisita da questa pianificazione.

schedule-cli-preview-current-close = Ora: richiederebbe una pausa del profilo attendendo il completamento delle scritture.

schedule-cli-preview-policies = Orario inesistente: salta finestra | Ripetuto: prima occorrenza | Dopo la sospensione: riconcilia l'ultima transizione

schedule-cli-unknown-guidance = Consulta schedule get prima di ripetere. Mantieni esattamente lo stesso nonce, la revisione e i parametri.

schedule-tui-day-mon = Lun

schedule-tui-day-tue = Mar

schedule-tui-day-wed = Mer

schedule-tui-day-thu = Gio

schedule-tui-day-fri = Ven

schedule-tui-day-sat = Sab

schedule-tui-day-sun = Dom

schedule-tui-days-required = Seleziona almeno un giorno

schedule-tui-distinct-times = Inizio e fine devono essere diversi

schedule-tui-read-first = Consulta la pianificazione con F5

schedule-tui-technical-error = Dettaglio tecnico, eventualmente abbreviato: { $detail }

schedule-tui-discarded = Intenzione locale scartata: { $request }. L'effetto sul demone non è stato ripetuto né annullato.

schedule-tui-edit-revisions = Modifica di r{ $revision } | Attuale r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = Giorni

schedule-tui-field-start = Avvia

schedule-tui-field-end = Fine

schedule-tui-field-zone = Fuso IANA

schedule-tui-field-preview = Anteprima

schedule-tui-field-save = Salva senza attivare

schedule-tui-field-use-revision = Usa la revisione attuale

schedule-tui-field-discard-edit = Scarta la modifica e carica i valori salvati

schedule-tui-field-back = Indietro, conserva le modifiche

schedule-tui-phase-awaiting-ack = In attesa della ricevuta

schedule-tui-phase-awaiting-barrier = In attesa della persistenza delle scritture

schedule-tui-phase-indeterminate = Esito non confermato

schedule-tui-phase-settled = Confermato

schedule-tui-phase-rejected = Rifiutato

schedule-tui-phase-reconciled = Stato esaminato

schedule-cli-state-header = Pianificazione r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = Ultimo risultato: { $result }

schedule-cli-state-override = Controllo manuale fino a: { $time }

schedule-cli-state-transition = Ultima transizione: { $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = Ricevuta: { $request } / { $digest }

schedule-cli-preview-computed = Calcolato il: { $time } | tzdb { $version }

schedule-cli-preview-open = Consenti | { $time }

schedule-cli-preview-close = Pausa | { $time }

schedule-cli-preview-omitted = Finestre saltate: { $count }

schedule-cli-preview-stamp = Identificatore dell'anteprima: { $stamp }

schedule-cli-error-days = Usa i nomi ISO dei giorni della settimana separati da virgole: mon,tue,wed,thu,fri,sat,sun

schedule-cli-error-repeat-day = Giorno della settimana ripetuto

schedule-cli-error-empty-days = Seleziona almeno un giorno

schedule-cli-error-stamp = L'identificatore dell'anteprima deve avere 64 cifre esadecimali minuscole

schedule-cli-transport-error = Il demone di pianificazione non è stato confermato. Dettaglio tecnico: { $detail }

schedule-cli-unknown-detail = Esito non confermato: { $detail }

schedule-cli-unknown-intent = Conserva questa intenzione: { $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = Pianificazione settimanale del profilo, con anteprima e attivazione esplicite.

schedule-cli-help-policies = Salvare disattiva. Disattivare o rimuovere non riprende il profilo. Gap=SkipWindow (orario inesistente: salta finestra) · Fold=Earlier (ripetuto: prima occorrenza) · Misfire=ReconcileLatest (transizione mancata: riconcilia la più recente).

schedule-cli-help-get = Consulta la configurazione, il controllo manuale e l'ultimo risultato senza eseguire azioni.

schedule-cli-help-preview = Visualizza fino a quattro transizioni senza salvare né attivare.

schedule-cli-help-save = Salva sempre senza attivare e mantieni la pausa del profilo.

schedule-cli-help-enable = Attiva con l'anteprima del demone e il controllo CAS del profilo. Non avvia le attività trattenute in coda né ritenta quelle non riuscite.

schedule-cli-help-disable = Disattiva gli effetti futuri senza mai riprendere una pausa del profilo.

schedule-cli-help-remove = Rimuovi la configurazione conservando le attività, i file e la pausa attuale.

schedule-cli-help-days = Giorni di inizio: mon,tue,wed,thu,fri,sat,sun. Lunedì è il bit 0.

schedule-cli-help-start = Orario civile di inizio HH:MM nel formato a 24 ore.

schedule-cli-help-end = Orario di fine distinto in HH:MM. Un orario precedente all'inizio indica il giorno seguente.

schedule-cli-help-zone = Fuso IANA esatto, ad esempio America/Mexico_City. Il demone ne convalida le regole.

schedule-cli-help-request = UUID dell'intenzione. Durante la riconciliazione conserva la revisione e i parametri originali.

schedule-cli-help-revision = Revisione rilevata della pianificazione. Se omessa, verrà letta una volta.

schedule-cli-help-profile-revision = Revisione del controllo del profilo associata all'identificatore dell'anteprima originale.

schedule-cli-help-preview-stamp = Identificatore esatto dell'anteprima. Senza queste opzioni viene letto lo stato e viene richiesta una nuova anteprima.

schedule-cli-help-limit = Numero di transizioni da 1 a 4.

schedule-cli-help-json = Output JSON con versione, senza aggiornamenti di avanzamento sullo standard output.

schedule-cli-help-no-color = Disattiva i colori. Rispetta anche NO_COLOR.

schedule-cli-help-lang = Lingua dei messaggi visualizzati.

schedule-cli-help-profile = Profilo locale condiviso del demone.

pc-phase-running = Ammissioni aperte

pc-phase-pausing = Pausa in corso: in attesa delle scritture

pc-phase-paused = Profilo in pausa

pc-action-pause = Metti in pausa il profilo

pc-action-continue = Continua il profilo

pc-conflict = Il profilo è cambiato. Aggiorna lo stato prima di inviare un'altra richiesta. Codice: { $code }.

pc-barriers = Attendi il completamento delle scritture in sospeso e aggiorna il profilo. Codice: { $code }.

pc-indeterminate = Consulta la ricevuta della stessa richiesta prima di agire di nuovo. Codice: { $code }.

pc-invalid = Lo stato del profilo non è valido. Aggiorna l'ultima rilevazione. Codice: { $code }.
