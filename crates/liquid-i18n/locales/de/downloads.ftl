downloads-link-archive-file = Füge den direkten Dateilink ein oder wähle unter Links eine Datei aus der Sammlung aus.
downloads-link-gofile = Kopiere den direkten Downloadlink der Datei von GoFile und füge ihn hier ein.
downloads-link-onefichier = Warte auf 1fichier oder schließe dort die Überprüfung ab. Füge dann den Downloadlink ein.
downloads-gui-other = Weitere Optionen
downloads-link-invalid = Füge den vollständigen Dateilink ein.
downloads-link-single = Verwende einen öffentlichen Link zu einer einzelnen Datei ohne Passwort.
downloads-link-mega-key = Kopiere den vollständigen MEGA-Link mit dem Schlüssel nach #.
downloads-link-private = Prüfe im Browser, ob du die Datei ohne Anmeldung herunterladen kannst.
downloads-link-quota = Die Website begrenzt Downloads. Versuche es später erneut.
downloads-link-temporary = MEGA ist nicht verfügbar. Versuche es später erneut.
downloads-link-integrity = Die Datei stimmt nicht mit dem MEGA-Link überein. Prüfe den Link und lade die Datei erneut herunter.
## Downloads. Missing translations use the English catalog.

downloads-section-downloads = Downloads

downloads-section-links = Links

downloads-section-queues = Warteschlangen

downloads-section-automations = Automatisierungen

downloads-section-settings = Einstellungen

downloads-section-library = Bibliothek

downloads-state-held = In Warteschlange gespeichert

downloads-state-queued = In Warteschlange

downloads-state-transferring = Wird heruntergeladen

downloads-state-pausing = Wird angehalten

downloads-state-paused = Angehalten

downloads-state-cancelling = Abbruch läuft

downloads-state-finalizing = Wird abgeschlossen

downloads-state-completed = Abgeschlossen

downloads-state-cancelled = Abgebrochen

downloads-state-failed = Fehlgeschlagen

downloads-state-interrupted = Unterbrochen

downloads-control-start = Starten

downloads-control-pause = Anhalten

downloads-control-resume = Fortsetzen

downloads-control-retry = Erneut versuchen

downloads-control-cancel = Abbrechen

downloads-control-renew-source = Quelle erneuern

downloads-control-replace-source = Quelle ersetzen

downloads-control-set-policy = Richtlinie anwenden

downloads-control-set-mirrors = Spiegelserver anwenden

downloads-control-set-job-queue = Warteschlange zuweisen

downloads-control-apply-job-options = Optionen anwenden

downloads-phase-awaiting-ack = Bestätigung ausstehend

downloads-phase-awaiting-barrier = Warten auf dauerhafte Speicherung

downloads-phase-indeterminate = Ergebnis unbestätigt. Prüfen Sie den aktuellen Status.

downloads-phase-settled = Bestätigter Status

downloads-phase-rejected = Anfrage abgelehnt

downloads-phase-reconciled = Status geprüft. Die ursprüngliche Annahme ist nicht belegt.

downloads-mode-auto = Automatisch

downloads-mode-sequential = Sequenziell

downloads-mode-manual = Manuell

downloads-verification-not-requested = Kein externer Vergleichswert

downloads-verification-pending = SHA-256-Vergleich ausstehend

downloads-verification-matched = Stimmt mit der angegebenen Referenz überein

downloads-verification-mismatch = Weicht von der angegebenen Referenz ab

downloads-reason-abbreviated = Öffentliches Messdetail gekürzt. Der private Datensatz bleibt erhalten.

downloads-reason-sequential = Ein Datenstrom beim Start oder bei sequenzieller Übertragung

downloads-reason-measuring = Messung vor dem Erhöhen der Datenstromzahl

downloads-reason-exploring = Zusätzliche Datenströme im Test. Sie bleiben nur bei gemessenem Gewinn aktiv.

downloads-reason-gain-confirmed = Zusätzliche Datenströme verbesserten die Rate in zwei Messfenstern

downloads-reason-no-gain = Datenstromzahl wegen fehlenden messbaren Gewinns reduziert

downloads-reason-errors = Datenstromzahl wegen Übertragungsfehlern reduziert

downloads-reason-disk = Warten auf Schreiber und Prüfpunkte

downloads-reason-writer-observed = Schreibwartezeit erkannt. Es wird geprüft, ob sie anhält.

downloads-reason-rate = Warten wegen Ratenbudget oder Serverbeschränkung

downloads-reason-resource = Durch gemeinsame Ressourcen begrenzt

downloads-reason-remaining = Zu wenig verbleibende Daten für weitere Datenströme

downloads-reason-manual = Konfigurierte Obergrenze unter Berücksichtigung gemeinsamer Grenzen

downloads-reason-cooling = Warten vor einem erneuten Parallelitätstest

downloads-reason-unknown = Unzureichende Messdaten

downloads-resume-held = In der Warteschlange gespeichert, wartet auf Start. Der Server wurde nicht kontaktiert und keine Datei erstellt.

downloads-resume-candidate = Mögliche Wiederaufnahme. Die Engine prüft Datei und Serverversion, bevor sie vorhandene Byte wiederverwendet.

downloads-resume-unavailable = Kein Prüfpunkt für die Wiederaufnahme verfügbar. Ein Neustart bei null muss ausdrücklich angefordert werden.

downloads-error-technical = Technisches Detail, möglicherweise gekürzt: { $detail }. Prüfen Sie den Zustand, bevor Sie erneut eingreifen.

downloads-cli-field = { $label }: { $value }

downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }

downloads-cli-unknown = unbekannt

downloads-cli-unlimited = Unbegrenzt

downloads-cli-queue-priority = Warteschlange und Priorität

downloads-cli-applied-policy = Angewandte Richtlinie

downloads-cli-applied-directory = Angewandtes Verzeichnis

downloads-cli-destination = Ziel

downloads-cli-origin = Ursprung

downloads-cli-durable-bytes = Dauerhaft gespeicherte Bytes

downloads-cli-generation = Generation

downloads-cli-policy = Modus: { $mode } · Datenstromgrenze: { $streams } · Auftragsratengrenze: { $rate }

downloads-cli-metrics = Nutzdatenrate: { $rate } · Aktive Datenströme: { $streams } · Geschätzte Restzeit: { $eta }

downloads-cli-engine-decision = Entscheidung der Download-Engine

downloads-cli-mirrors = Spiegelserver (Neustart bei null, SHA-256-Referenz bleibt erhalten)

downloads-cli-verification = Überprüfung

downloads-cli-reference = Angegebene SHA-256-Referenz

downloads-cli-calculated = Berechneter SHA-256-Wert

downloads-cli-fingerprint-only = Lokaler Fingerabdruck ohne Referenzvergleich.

downloads-cli-no-authenticity = Eine Übereinstimmung bestätigt den Vergleich mit der angegebenen Referenz und belegt keine Echtheit.

downloads-error-conflict = Der Auftrag hat sich seit der letzten Abfrage geändert. Aktualisieren Sie die Details und prüfen Sie die Aktion, bevor Sie eine weitere Anfrage senden. Code: { $code }.

downloads-error-state = Diese Aktion ist im aktuellen Zustand nicht verfügbar. Aktualisieren Sie die Details und behalten Sie die ursprüngliche Anfrage bei, bis das Ergebnis feststeht. Code: { $code }.

downloads-error-not-found = Dieser Eintrag ist nicht mehr verfügbar. Aktualisieren Sie den Katalog. Dieses Ergebnis erstellt keinen Download und startet keinen neu. Code: { $code }.

downloads-error-resume = Eine sichere Fortsetzung lässt sich derzeit nicht bestätigen. Prüfen Sie den Zustand und die dauerhaft gespeicherten Datenbereiche, bevor Sie sich für einen Neustart von vorn entscheiden. Code: { $code }.

downloads-error-integrity = Die Integritätsprüfung hat eine Abweichung festgestellt. Bewahren Sie die Daten auf und prüfen Sie Datei und Referenzwert, bevor Sie fortfahren oder neu starten. Code: { $code }.

downloads-error-resource-unavailable = Der Server hat die Datei nicht gefunden. Prüfen Sie den ursprünglichen Link und geben Sie unter Link ändern einen Ersatz an. Code: { $code }.

downloads-error-network = Die Übertragung konnte nicht fortgesetzt werden. Prüfen Sie Verbindung und bestätigten Zustand vor einem neuen Versuch. Die Fortschrittsanzeige bestätigt keine dauerhaft gespeicherten Bytes. Code: { $code }.

downloads-error-destination = Das Ziel existiert bereits und wird nicht überschrieben. Wählen Sie ein anderes Ziel oder prüfen Sie die vorhandene Datei, bevor Sie fortfahren. Code: { $code }.

downloads-error-storage = Ein Speichervorgang konnte nicht bestätigt werden. Starten Sie den Daemon neu, um den Zustand abzugleichen. Prüfen Sie vor dem Fortsetzen den Datenträger und die Berechtigungen. Code: { $code }.

downloads-cli-schedule-review = Zeitplan prüfen, neue Aufnahmen sind gesperrt. Verwenden Sie schedule get oder schedule disable. Die manuelle Profilsteuerung kann die Aufnahme weiterhin erlauben.

downloads-cli-control-view = Steuerungsansicht: resident / Datensätze: { $resident } / { $total } · Aktiv: { $active }

downloads-cli-resident-only = Diese Liste enthält nur residente Aufträge. Mit liquid jobs list durchsuchen Sie den gesamten Katalog.

downloads-cli-empty = Keine Downloads. Verwenden Sie liquid add oder liquid tui.

downloads-cli-accepted = Vorgang angenommen.

downloads-cli-all = Alle

downloads-cli-catalog = Katalog: { $shown } / { $total } · Status: { $filter } · Warteschlange: { $queue }

downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }

downloads-cli-search = Wörtliche Suche

downloads-cli-older = Ältere

downloads-cli-newer = Neuere

downloads-cli-help-add = Dem Profildaemon einen HTTP/HTTPS-Download hinzufügen.

downloads-cli-help-list = Residente Aufträge und Steuerungsstatus lesen. jobs list durchsucht den Katalog.

downloads-cli-help-inspect = Details und bestätigten Status eines Auftrags anhand seiner UUID lesen.

downloads-cli-help-start = Einen gespeicherten Warteschlangeneintrag ausdrücklich starten.

downloads-cli-help-pause = Pause mit Schreibbarriere anfordern. Der Beleg allein bestätigt den Status Pausiert nicht.

downloads-cli-help-resume = Wiederaufnahme nach erneuter Prüfung von Datei und Server anfordern.

downloads-cli-help-retry = Ausdrücklich bei null neu starten.

downloads-cli-help-cancel = Auftrag abbrechen und Daten entsprechend seinem Status erhalten.

downloads-cli-help-jobs = Katalog seitenweise durchsuchen oder eine Aktion für bestimmte Downloadrevisionen prüfen.

downloads-cli-help-jobs-list = Bis zu 32 Aufträge je Seite mit Filtern, Suche und Cursorn lesen.

downloads-tui-waiting-for-daemon-confirmation = Warten auf Bestätigung des Daemons.

downloads-tui-waiting-for-the-write-barrier-no-final = Warten auf die Schreibbarriere. Ein Endstatus ist noch nicht bestätigt.

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = Ergebnis unbestimmt. F5 prüft dieselbe UUID. Wiederholen Sie die Aktion noch nicht.

downloads-tui-current-state-inspected-the-original-acceptance-is = Aktueller Status geprüft. Die ursprüngliche Annahme ist unbestätigt.

downloads-tui-add-download = Download hinzufügen

downloads-tui-details = Details

downloads-tui-recovering-inspection-is-available-wait-before-changing = Wiederherstellung läuft. Die Detailansicht ist verfügbar. Warten Sie, bevor Sie Aufträge ändern.

downloads-tui-waiting-for-confirmation = Bestätigung ausstehend…

downloads-tui-pausing-saving-pending-writes = Pause wird vorbereitet, ausstehende Daten werden geschrieben…

downloads-tui-s-start = s Starten

downloads-tui-p-pause = p Anhalten

downloads-tui-r-resume = r Fortsetzen

downloads-tui-r-restart = R Neu starten

downloads-tui-u-change-link = u Link ändern

downloads-tui-o-o-policy = o/O Richtlinie

downloads-tui-v-queue = v Warteschlange

downloads-tui-m-mirrors = m Spiegelserver

downloads-tui-c-cancel = c Abbrechen

downloads-tui-the-profile-is-recovering-keep-the-draft = Das Profil wird wiederhergestellt. Behalten Sie den Entwurf und warten Sie. Datensätze können weiterhin geprüft werden.

downloads-tui-the-record-is-retired-keep-the-draft = Der Datensatz wurde entfernt. Behalten Sie den Entwurf und prüfen Sie seinen Beleg in der Bibliothek.

downloads-tui-record-continuity-was-lost-inspect-this-uuid = Die Kontinuität des Datensatzes ist unklar. Prüfen Sie diese UUID vor dem Anwenden von Änderungen.

downloads-tui-inspect-the-pending-action-s-result-first = Prüfen Sie zuerst das Ergebnis der ausstehenden Aktion.

downloads-tui-pause-the-job-to-edit-it-mirrors = Pausieren Sie den Auftrag vor der Bearbeitung. Spiegelserver benötigen eine angegebene SHA-256-Referenz.

downloads-tui-cancellation-is-unavailable-in-this-state = In diesem Status ist kein Abbruch möglich.

downloads-tui-pause-or-stop-the-job-before-changing = Pausieren oder stoppen Sie den Auftrag, bevor Sie seinen Link ändern.

downloads-tui-no-candidate-checkpoint-r-can-restart-from = Kein geeigneter Prüfpunkt. R startet bei null neu, wenn der Status dies zulässt.

downloads-tui-action-unavailable-in-this-state-wait-for = Aktion in diesem Status nicht verfügbar. Warten Sie auf die Bestätigung oder prüfen Sie die Details.

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    Terminal auf mindestens 40 × 14 vergrößern.
    q Client schließen

downloads-tui-filter-queues = Warteschlangen filtern

downloads-tui-apply-options = Optionen anwenden

downloads-tui-queue-and-options = Warteschlange und Optionen

downloads-tui-add-download-2 = Download hinzufügen

downloads-tui-help = Hilfe

downloads-tui-connected = Verbunden

downloads-tui-connecting = Verbindung wird hergestellt...

downloads-tui-cancel-this-download = Diesen Download abbrechen?

downloads-tui-the-transfer-will-stop-the-partial-file = Die Übertragung wird beendet. Die Teildatei bleibt erhalten.

downloads-tui-c-confirm-cancellation-esc-back = c Abbruch bestätigen  Esc Zurück

downloads-tui-restart-from-zero = Bei null neu starten?

downloads-tui-the-previous-partial-file-is-kept = Die bisherige Teildatei bleibt erhalten.

downloads-tui-r-confirm-restart-esc-back = R Neustart bestätigen  Esc Zurück

downloads-tui-downloads-will-continue-in-the-daemon = Die Übertragungen laufen weiter.

downloads-tui-q-enter-close-client-esc-back = q/Eingabe Client schließen  Esc Zurück

downloads-tui-f7-automations-weekly-schedule = F7          Automatisierung: wöchentlicher Zeitplan

downloads-tui-f6-manual-profile-control-in-downloads = F6          Manuelle Profilsteuerung unter Downloads

downloads-tui-a-add-an-http-https-download = a           HTTP/HTTPS-Download hinzufügen

downloads-tui-settings-keeps-the-current-form = ,           Einstellungen, aktuelles Formular behalten

downloads-tui-literal-name-uuid-search-enter-applies = /           Wörtliche Suche nach Name/UUID, Eingabe wendet an

downloads-tui-t-state-f-queue-newer-older-f5 = t Status  f Warteschlange  [ Neuer  ] Älter  F5 Erste Seite

downloads-tui-up-down-select-pageup-pagedown-scroll = Hoch/Runter Auswählen, Bild auf/ab zum Blättern

downloads-tui-enter-inspect-selection = Eingabe     Auswahl prüfen

downloads-tui-c-cancel-selection-with-confirmation = c           Auswahl mit Bestätigung abbrechen

downloads-tui-s-start-a-job-saved-in-queue = s           Gespeicherten Warteschlangenauftrag starten

downloads-tui-p-pause-and-save-pending-writes = p           Pausieren und ausstehende Schreibvorgänge sichern

downloads-tui-r-resume-after-revalidation = r           Nach erneuter Prüfung fortsetzen

downloads-tui-r-restart-from-zero-confirm = R           Bei null neu starten (bestätigen)

downloads-tui-u-change-link-and-restart-confirm = u           Link ändern und neu starten (bestätigen)

downloads-tui-o-m-policy-mirrors = o / m       Vorgaben / Spiegelserver

downloads-tui-g-shared-profile-limits = g           Gemeinsame Profilgrenzen

downloads-tui-tab-next-field-in-the-form = Tab         Nächstes Formularfeld

downloads-tui-ctrl-u-clear-the-field-being-edited = Strg+U      Bearbeitetes Feld leeren

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Strg+C  Trennen, ohne die Aufträge zu stoppen

downloads-tui-esc-enter-back = Esc/Eingabe Zurück

downloads-tui-selected-uuid-outside-page-enter-inspects = Gewählte UUID außerhalb der Seite. Eingabe zeigt ihre Details.

downloads-tui-f5-inspect-this-uuid = F5 Diese UUID prüfen

downloads-tui-awaiting-acknowledgement-durable-barrier = Warten auf Bestätigung oder dauerhafte Speicherung

downloads-tui-q-ctrl-c-close-client = q/Strg+C Client schließen

downloads-tui-n-prepare-new-download-esc-keep-receipt = n Neuen Download vorbereiten
    Esc Beleg behalten und zurück

downloads-tui-search-type-enter-apply-esc-finish-editing = Suche: eingeben  Eingabe Anwenden  Esc Bearbeitung beenden

downloads-tui-r-confirm-restart-esc-enter-back = R Neustart bestätigen  Esc/Eingabe Zurück

downloads-tui-c-confirm-cancellation-esc-enter-back = c Abbruch bestätigen  Esc/Eingabe Zurück

downloads-tui-q-enter-close-client-esc-back-2 = q/Eingabe Client schließen  Esc Zurück

downloads-tui-esc-enter-back-2 = Esc/Eingabe Zurück

downloads-tui-f5-refresh-h-library-esc-back-q = F5 Aktualisieren  h Bibliothek  Rücktaste/Esc Zurück  q Beenden

downloads-tui-f6-profile-a-add-l-links-b = F6 Profil  a Hinzufügen  l Links  b Warteschlangen
    h Bibliothek  , Einstellungen  / Suchen  g ? q

downloads-tui-schedule-review-disable-f7-blocked = Zeitplan: F7 prüfen/deaktivieren | gesperrt

downloads-tui-profile-status-pending-f6 = Profilstatus ausstehend | F6

downloads-tui-profile-pausing-f6-barriers = Profilpause wird vorbereitet | F6 | Schreibbarrieren

downloads-tui-profile-paused-f6-queue-waiting = Profil pausiert | F6 | Warteschlange wartet

downloads-tui-all = Alle

downloads-tui-unavailable = Nicht verfügbar

downloads-tui-loading = Wird geladen

downloads-tui-error = Fehler

downloads-tui-changed-f5 = Geändert: F5

downloads-tui-draft-search-enter-applies = Suchentwurf: Eingabe anwenden

downloads-tui-reading-the-daemon-catalog = Downloads werden geladen…

downloads-tui-f5-retries-no-resident-jobs-does-not = Mit F5 aktualisieren.

downloads-tui-no-rows-in-this-scope = Keine Zeilen in dieser Auswahl.

downloads-tui-review-search-state-queue-or-press-f5 = Prüfen Sie Suche, Status oder Warteschlange oder öffnen Sie mit F5 die erste Seite.

downloads-tui-your-next-download-starts-here = Hier können Sie Ihren nächsten Download starten.

downloads-tui-press-a-to-enter-a-url-and = Drücken Sie a, um URL und Zieldatei einzugeben.

downloads-tui-the-same-queue-is-available-on-the = Dieselbe Warteschlange ist auch auf dem Desktop verfügbar.

downloads-tui-record-retired-f5-refreshes = Datensatz entfernt, F5 zum Aktualisieren

downloads-tui-wait-review-schedule = Warten: Zeitplan prüfen

downloads-tui-wait-profile-pause = Warten: Profilpause

downloads-tui-name = Name

downloads-tui-state-received = Status / empfangen

downloads-tui-state = Status

downloads-tui-received-total = Empfangen / gesamt

downloads-tui-record-retired = Datensatz entfernt

downloads-tui-it-contains-no-executable-job-or-file = Er enthält weder einen ausführbaren Auftrag noch einen Dateipfad.

downloads-tui-h-library-f5-inspect-receipt-esc-back = h Bibliothek  F5 Beleg prüfen  Rücktaste/Esc Zurück

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5 prüft dieselbe UUID erneut. Esc behält die Auswahl und kehrt zurück.

downloads-tui-unknown = unbekannt

downloads-tui-saving-pending-writes-before-confirming-the-pause = Ausstehende Schreibvorgänge werden vor der Pausenbestätigung gesichert.

downloads-tui-calculated-sha-256 = Berechneter SHA-256-Wert:

downloads-tui-supplied-reference-sha-256 = Angegebene SHA-256-Referenz:

downloads-tui-a-match-does-not-establish-authenticity = Eine Übereinstimmung belegt keine Echtheit.

downloads-tui-local-fingerprint-without-reference-comparison = Lokaler Fingerabdruck ohne Referenzvergleich.

downloads-tui-public-diagnostic-abbreviated-private-record-retained = Öffentliche Diagnose gekürzt. Der private Datensatz bleibt erhalten.

downloads-tui-esc-back = Rücktaste/Esc Zurück

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = In Wiederherstellung: { $count }

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = Empfangen: { $received } B · Dauerhaft: { $durable } B

downloads-tui-filter-all = Alle

downloads-tui-page-newer = Neuere

downloads-tui-page-older = Ältere

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t Status  f Warteschlange  [ { $newer }  ] { $older }  F5

downloads-tui-size-unknown = unbekannt

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = Benutzerdefiniert

downloads-tui-origin-global = Global vererbt

downloads-tui-origin-global-revision = Global r{ $revision }

downloads-tui-origin-profile = Profil { $id } r{ $revision }

downloads-tui-origin-batch = Stapel { $id } r{ $revision }

downloads-tui-origin-queue = Geerbt von Warteschlange { $id } r{ $revision }

downloads-tui-origin-mixed = Quellen je Feld

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = Datensatz wird geladen…

downloads-tui-record-unavailable = Datensatz in dieser Ansicht nicht verfügbar.

downloads-tui-loading-record-revision = Datensatzrevision wird geladen…

downloads-tui-record-observation = Zuletzt erfasste Datensatzrevision

downloads-tui-metrics = { $rate } | { $streams ->
        [one] { $streams } Datenstrom
       *[other] { $streams } Datenströme
    } | Restzeit { $eta }

downloads-tui-job-id = ID: { $id }

downloads-tui-detail-destination = Ziel: { $value }

downloads-tui-detail-source = Ursprung: { $value }

downloads-tui-detail-received = Empfangen: { $value }

downloads-tui-detail-durable = Dauerhaft gespeicherte Byte: { $bytes }

downloads-tui-detail-generation = Generation: { $generation }

downloads-tui-priority-low = Niedrig

downloads-tui-priority-normal = Normal

downloads-tui-priority-high = Hoch

downloads-tui-detail-queue = Warteschlange und Priorität: { $id } / { $priority }

downloads-tui-detail-policy-origin = Angewendete Vorgaben: { $origin }

downloads-tui-detail-directory-origin = Angewendetes Verzeichnis: { $origin }

downloads-tui-origin-mode = Modus: { $origin }

downloads-tui-origin-streams = Datenströme: { $origin }

downloads-tui-origin-rate = Rate: { $origin }

downloads-tui-detail-verification = Prüfung: { $value }

downloads-tui-public-technical-message = Öffentliches technisches Detail: { $value }

downloads-tui-public-technical-action = Öffentliche technische Aktion: { $value }

downloads-tui-detail-transfer-policy = Modus: { $mode } · Obergrenze: { $ceiling }

downloads-tui-rate-unlimited = keine eigene Auftragsgrenze (gemeinsame Grenzen gelten weiterhin)

downloads-tui-detail-rate-cap = Ratengrenze des Auftrags: { $rate }

downloads-tui-detail-mirrors = Spiegelserver (Neustart bei null, SHA-256 erforderlich): { $value }

downloads-gui-all-queues = Alle Warteschlangen

downloads-gui-alternatives = Alternativen…

downloads-gui-applied-policy = Angewandte Richtlinie

downloads-gui-back = Zurück

downloads-gui-cancel-confirm = Abbruch bestätigen

downloads-gui-cancel-confirm-label = Abbruch des Downloads bestätigen

downloads-gui-cancel-download = Download abbrechen

downloads-gui-catalog-draft = Drücke im Suchfeld die Eingabetaste, um die Änderungen anzuwenden.

downloads-gui-catalog-pending = Downloads werden aktualisiert…

downloads-gui-catalog-stale = Der Katalog hat sich geändert. Aktualisieren Sie ab der ersten Seite. Suche und Details bleiben erhalten.

downloads-gui-change-link = Link ändern…

downloads-gui-concurrency-label = Entscheidung zur Parallelität

downloads-gui-connected = Verbunden

downloads-gui-connected-stale = Verbunden · Status veraltet

downloads-gui-connecting = Verbindung wird hergestellt…

downloads-gui-control-barrier = Warten auf die Schreibbarriere. Der Endstatus ist noch nicht bestätigt.

downloads-gui-control-indeterminate = Ergebnis unbestimmt. Prüfen Sie den aktuellen Status vor einem neuen Versuch.

downloads-gui-control-reconciled = Aktueller Status geprüft. Die ursprüngliche Anfrage bleibt unbestätigt.

downloads-gui-destination = Ziel

downloads-gui-destination-origin = Herkunft des Ziels

downloads-gui-detail-elsewhere = Die ausgewählten Details gehören zu einem Eintrag außerhalb dieser Seite. Ein Seitenwechsel bricht ihn weder ab noch entfernt er ihn.

downloads-gui-diagnostic-abbreviated = Öffentliche Diagnose gekürzt. Der private Datensatz bleibt erhalten.

downloads-gui-durable-label = Dauerhaft auf Datenträger

downloads-gui-empty-help = Ändern Sie Filter oder Suche und aktualisieren Sie die Ergebnisse, oder fügen Sie oben einen Link hinzu.

downloads-gui-empty-title = Keine Downloads in diesen Ergebnissen

downloads-gui-eta-label = Geschätzte Restzeit

downloads-gui-eta-unavailable = Keine zuverlässige Schätzung

downloads-gui-expected-sha256 = Angegebene SHA-256-Referenz

downloads-gui-field-options = Wirksame Optionen je Feld…

downloads-gui-filter-by-queue = Downloads nach Warteschlange filtern

downloads-gui-filter-by-state = Downloads nach Status filtern

downloads-gui-inspect-by-id = Details nach UUID

downloads-gui-inspected-id = Geprüfte UUID

downloads-gui-inspection-not-observed = Diese UUID fehlt im beobachteten Steuerungsstatus. Aktualisieren Sie die Ansicht, um den Datensatz zu prüfen. Das Fehlen belegt keine Entfernung.

downloads-gui-inspection-unconfirmed = Details unbestätigt

downloads-gui-list-keyboard = Die Pfeiltasten wechseln die Zeile. Die Leertaste markiert einen Download oder hebt die Markierung auf. Sie können auch die Schaltfläche Markieren jeder Zeile verwenden und dann eine Aktion zur Prüfung wählen. Eingabe öffnet die Übersicht. S startet einen gespeicherten Auftrag, P pausiert, R setzt fort und Umschalt+R öffnet den Neustart.

downloads-gui-loading-help = Die Warteschlange und der Verlauf dieses Profils werden gelesen.

downloads-gui-loading-title = Downloads werden geladen

downloads-gui-local-sha256 = Lokaler SHA-256-Fingerabdruck

downloads-gui-lookup-label = Datensatzsuche

downloads-gui-lookup-pending = Die gewählte UUID wird gelesen. Die bisherigen Details bleiben bis zur Antwort erhalten.

downloads-gui-mirrors-empty = Keine Alternativen konfiguriert

downloads-gui-mirrors-label = Alternative Ursprünge

downloads-gui-newer = Neuere

downloads-gui-older = Ältere

downloads-gui-operation-busy = Warten Sie auf die Bestätigung des laufenden Vorgangs, bevor Sie einen weiteren senden.

downloads-gui-options = Optionen…

downloads-gui-origin = Ursprung

downloads-gui-overview = Übersicht

downloads-gui-overview-accessible = Downloadübersicht

downloads-gui-pausing = Wird angehalten…

downloads-gui-payload-cap-label = Nutzdatengrenze

downloads-gui-payload-unlimited = Keine Grenze pro Auftrag

downloads-gui-queue-options = Warteschlange und Priorität…

downloads-gui-queue-priority-label = Warteschlange / Priorität

downloads-gui-queue-unavailable = Warteschlange nicht verfügbar

downloads-gui-received = Empfangen

downloads-gui-recovery-cancelled = Download abgebrochen. Beim Neustart ab null bleibt die bisherige temporäre Datei erhalten.

downloads-gui-recovery-held = In der Warteschlange gespeichert. Der Download wartet auf Start. Sie können seine Optionen bearbeiten oder ihn abbrechen.

downloads-gui-recovery-mismatch = Der Fingerabdruck stimmt nicht mit der Referenz überein. Die temporäre Datei bleibt erhalten und wurde nicht veröffentlicht. Prüfen Sie die Referenz vor einem neuen Download.

downloads-gui-recovery-pausing = Ausstehende Schreibvorgänge werden vor der Pause gesichert.

downloads-gui-recovery-resumable = Gespeicherte Daten können möglicherweise wiederverwendet werden. Vor der Fortsetzung werden Datei und Server erneut geprüft.

downloads-gui-recovery-unavailable = Es gibt keinen gültigen Prüfpunkt zur Wiederaufnahme. Sie können bei null neu starten und die bisherige temporäre Datei behalten.

downloads-gui-refresh = Aktualisieren

downloads-gui-refresh-first = Erste Seite aktualisieren

downloads-gui-resources = Ressourcen

downloads-gui-resources-accessible = Profilgrenzen und logische Speichernutzung

downloads-gui-restart = Von vorn beginnen…

downloads-gui-restart-confirm = Neustart bestätigen

downloads-gui-restart-confirm-label = Neustart bei null bestätigen

downloads-gui-retired-label = Datensatz entfernt

downloads-gui-retired-record = Entfernter Datensatz

downloads-gui-retry-stale = Der Auftrag hat sich geändert oder die Verbindung wurde getrennt. Prüfen Sie den Status vor dem Neustart.

downloads-gui-search = Suchen

downloads-gui-search-accessible = Downloads nach Name oder UUID suchen. Eingabe wendet die Suche an.

downloads-gui-sections = Bereiche

downloads-gui-settings-shortcut = Einstellungen, Strg+Komma

downloads-gui-status = Status

downloads-gui-record-inspected = Datensatz geprüft · Revision { $revision }

downloads-gui-streams-label = Aktive Datenströme / Grenze

downloads-gui-switch-language = Sprache wechseln

downloads-gui-throughput-label = Nutzdatenrate

downloads-gui-transfer-mode = Übertragungsmodus

downloads-gui-unread-help = Prüfe die Verbindung zum lokalen Dienst und aktualisiere die Liste.

downloads-gui-unread-title = Downloads nicht verfügbar

downloads-gui-verification-label = Vergleich

downloads-gui-your-downloads = Ihre Downloads

downloads-gui-inspect-current = Aktuellen Status prüfen

downloads-gui-job-operation = Auftragsvorgang

downloads-gui-keyboard-help = Strg+N Hinzufügen · Strg+F Suchen · ↑↓ Wählen · Eingabe Details · Strg+Bild auf/ab Neuer/Älter · Strg+R Erste Seite · S Starten · P Pausieren · R Fortsetzen. Beim Schließen laufen Downloads weiter.

downloads-gui-pending-configuration = Konfigurationsbestätigung ausstehend. Bearbeitete Felder bleiben erhalten.

downloads-gui-pending-links = Bestätigung des Linkstapels ausstehend. Seine Einträge und dieser Downloadentwurf bleiben erhalten.

downloads-gui-pending-resources = Ressourcenbestätigung ausstehend. Bearbeitete Felder bleiben erhalten.

downloads-gui-reconnect = Erneut verbinden

downloads-gui-reconnected-catalog = Verbindung wiederhergestellt. Aktualisieren Sie den Katalog. Seite und Suche bleiben erhalten.

downloads-gui-reconnected-detail = Verbindung wiederhergestellt. Prüfen Sie diese UUID erneut. Ihr letzter bekannter Status bleibt erhalten.

downloads-gui-actions-aria = Aktionen: { $name }

downloads-gui-cancel-description = Abbrechen: { $name }. Dieser Download wird beendet. Teildatei und abgeschlossene Dateien bleiben erhalten.

downloads-gui-close = Schließen

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · Datensatz entfernt r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = Alle

downloads-gui-filter-state = Status: { $state }

downloads-gui-inspection-error = { $detail } Aktualisieren Sie diesen Datensatz für einen neuen Versuch, ohne einen Download zu starten.

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = Stapel { $id } r{ $revision }

downloads-gui-origin-custom = Benutzerdefiniert

downloads-gui-origin-global = Global vererbt

downloads-gui-origin-global-revision = Global r{ $revision }

downloads-gui-origin-mixed = Quellen je Feld

downloads-gui-origin-profile = Profil { $id } r{ $revision }

downloads-gui-origin-queue = Geerbt von Warteschlange { $id } r{ $revision }

downloads-gui-payload-cap = { $rate } Byte/s

downloads-gui-policy-origins = Modus: { $mode } · Datenströme: { $streams } · Rate: { $rate }

downloads-gui-priority-high = Hoch

downloads-gui-priority-low = Niedrig

downloads-gui-priority-normal = Normal

downloads-gui-problem-technical = Unübersetzter Auszug der ursprünglichen Diagnose: { $message } · Ursprüngliche Aktion: { $action }

downloads-gui-profile-summary = Profil: { $profile } · Aktiv: { $active }

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received } / unbekannt

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = Ausstehende Aufträge werden wiederhergestellt: { $pending }. Warten Sie mit Änderungen an Downloads bis zum Abschluss.

downloads-gui-retired-detail = Entfernter Datensatz · { $id } · r{ $previous } → r{ $revision } · Beleg { $sequence }. Der Beleg wird nach Abschluss der ausstehenden Aktion in der Bibliothek geöffnet. Es gibt keinen ausführbaren Auftrag.

downloads-gui-retry-description = Neu starten: { $name }. Der Download beginnt bei null. Die vorherige temporäre Datei wird separat aufbewahrt. Empfangen: { $received } · Dauerhaft gespeichert: { $durable }.

downloads-gui-row-retired = Datensatz { $id } entfernt. Prüfen Sie seinen Beleg oder aktualisieren Sie den Katalog.

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = Ergebnisse: { $filter }

downloads-gui-scope-queue = Ergebnisse: { $filter } · Warteschlange { $queue }

downloads-gui-scope-queue-search = Ergebnisse: { $filter } · Warteschlange { $queue } · Suche: { $search }

downloads-gui-scope-search = Ergebnisse: { $filter } · Suche: { $search }

downloads-gui-search-placeholder = Nach Name oder UUID suchen

downloads-gui-shown = Angezeigt: { $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }

downloads-units-size = { $amount } { $unit }

downloads-units-rate = { $amount } { $unit }/s

downloads-units-seconds = { $seconds } s

downloads-units-minutes = { $minutes } min { $seconds } s

downloads-units-hours = { $hours } h { $minutes } min { $seconds } s

downloads-gui-keyboard-settings = Tab wechselt zwischen Übertragung, Profilen, Ressourcen und Browserintegration · Strg+Komma öffnet die Einstellungen.

downloads-gui-keyboard-library = Strg+F Suchen · ↑↓ Wählen · Eingabe Prüfen · Esc Zurück. Öffnen und Anzeigen werden ausdrücklich ausgelöst. Beim Entfernen eines Datensatzes bleiben Dateien erhalten.

downloads-gui-keyboard-schedule = Tab wechselt zwischen Tagen, Uhrzeiten, Zone und Aktionen · Strg+Eingabe speichert deaktiviert · Strg+Umschalt+P fordert die Vorschau an · F5 aktualisiert Status und Revision und behält die Felder · Esc kehrt mit dem Entwurf zurück. Deaktivieren setzt das Profil nicht fort.

downloads-gui-keyboard-queues = Strg+Umschalt+Q Warteschlangen · Tab Nächstes Bedienelement · Esc Zurück. Die Priorität regelt die Aufnahme ohne die Bandbreite zu ändern. Der Daemon läuft nach dem Schließen weiter.

downloads-gui-keyboard-links = Strg+Umschalt+N Links · Strg+O Dateien importieren · Strg+Eingabe Prüfen · ↑↓ Zeile · Leertaste Einschließen · Eingabe Bearbeiten · Esc Zurück. Importieren und Einfügen starten keine Downloads.

downloads-gui-compact-exact = { $compact } ({ $exact })

downloads-cli-wait-detached = Client getrennt. Der Daemon behält den Auftrag.

downloads-cli-wait-timeout = Wartezeit abgelaufen. Der Daemon behält den Auftrag.

completion-cli-about = Ein Skript zur Befehlsvervollständigung auf stdout ausgeben. Das Erzeugen installiert es nicht und startet den Daemon nicht.

completion-cli-shell = Shell, die das Skript lädt.

completion-cli-script-only = Vervollständigungen sind Shellskripte. Lassen Sie --json zum Erzeugen eines Skripts weg.

completion-cli-write-failed = Vervollständigungsskript konnte nicht geschrieben werden

completion-cli-no-directory-match = Keine passenden Verzeichnisse

downloads-help-root = Liquid — Downloads mit einem lokalen Daemon verwalten

downloads-help-exits = Das Beenden der TUI oder Unterbrechen von --wait trennt den Client und behält den Auftrag. Exitcodes: 0 Erfolg, 1 Fehler, 2 Argumente, 3 Eingriff, 4 Daemon/Protokoll, 5 Zeitüberschreitung.

downloads-help-url = HTTP/HTTPS-Quell-URL.

downloads-help-output = Pfad zur Zieldatei. Vorhandene Dateien werden niemals überschrieben.

downloads-help-queue = UUID der Warteschlange. Ausgelassene Felder erben ihre Werte.

downloads-help-queue-revision = Warteschlangenrevision bei der ersten Annahme. Ohne Angabe wird sie zum Abgleich erneuter Versuche gelesen.

downloads-help-filename = Dateiname im geerbten Verzeichnis. Keinen Pfad angeben.

downloads-help-sha = SHA-256-Referenz mit 64 Hexadezimalziffern. Vor der Veröffentlichung ist eine Übereinstimmung erforderlich.

downloads-help-hold = Speichern, ohne zu starten. liquid start UUID startet den Download.

downloads-help-wait = Ergebnis abwarten. Eine Pause endet mit Code 3. Strg+C trennt nur den Client.

downloads-help-timeout = Sekunden für --wait, von 1 bis 31536000. Der Download läuft nach Ablauf weiter.

downloads-help-inherit-mode = Übertragungsmodus erben.

downloads-help-inherit-streams = Datenstromgrenze erben.

downloads-help-inherit-rate = Ratengrenze erben. --rate 0 hebt die eigene Grenze des Auftrags auf.

downloads-help-filter-scope = Liste filtern, ohne Aufträge zu ändern.

downloads-help-filter-missing = Nicht verfügbar: { $id }

downloads-error-rate-scope-capacity = Die verfügbaren Ratenlimits sind belegt oder ihr Guthaben füllt sich noch auf. Warten Sie und prüfen Sie den Auftrag vor einem neuen Versuch. Code: { $code }.

downloads-error-rate-scope-in-use = Eine andere Übertragung dieses Auftrags belegt noch das Ratenlimit. Warten Sie, bis sie beendet ist, und aktualisieren Sie den Zustand. Code: { $code }.

downloads-reason-queue-wait = Ein Datenstrom wartet auf die Ratengrenze der Warteschlange.

downloads-reason-budget-wait = Ein Datenstrom wartet auf ein lokales Ratenbudget.

downloads-cli-signal-unavailable = Das Interruptsignal ließ sich nicht empfangen. Der Daemon läuft weiter.

downloads-selection-mark = Markieren

downloads-selection-marked-row = Markiert · { $row }

downloads-selection-unmark = Markierung aufheben

downloads-selection-review = Auswahl prüfen

downloads-selection-apply = Anwenden

downloads-selection-clear = Auswahl leeren

downloads-selection-back = Zurück ohne Senden

downloads-selection-close = Schließen

downloads-selection-notice = Nur die aufgeführten Revisionen sind betroffen. Jeder Download hat ein eigenes Ergebnis. Eine angenommene Pause kann noch auf Schreibvorgänge warten.

downloads-selection-waiting = Warten auf den Beleg des Daemons.

downloads-selection-unconfirmed = Ergebnis unbestätigt. Prüfen Sie jede markierte UUID, bevor Sie das weitere Vorgehen wählen. Das Leeren der Ansicht bricht den Befehl weder ab noch wiederholt es ihn.

downloads-selection-result-title = Auswahlergebnisse

downloads-selection-operation = { $action } · Anfrage { $request }

downloads-selection-scope = { $count ->
    [one] 1 markierter Download
   *[other] { $count } markierte Downloads
    }

downloads-selection-target = { $id } · Revision { $revision }

downloads-selection-accepted = { $target } · Angenommen: { $state }, Revision { $revision }

downloads-selection-invalid = [{ $code }] Wählen Sie 1 bis 32 verschiedene UUIDs mit jeweils erfasster positiver Revision.

downloads-selection-full = [{ $code }] Alle 32 Plätze sind belegt. Heben Sie eine Markierung auf, bevor Sie einen weiteren Download markieren.

downloads-selection-duplicate = [{ $code }] Eine UUID kommt doppelt vor. Geben Sie jede UUID nur einmal an.

downloads-selection-uncertain-error = [{ $code }] Ergebnis unbestätigt. Prüfen Sie diese UUID vor einer weiteren Aktion.

downloads-selection-not-attempted = [{ $code }] Dieser Download blieb unbearbeitet, weil ein früheres Ergebnis unbestätigt war.

downloads-selection-tui-hint = Leertaste Markieren   M Prüfen

downloads-selection-tui-review-keys = Links/Rechts Aktion   Hoch/Runter Blättern   Eingabe Prüfen   X Leeren   Esc Zurück

downloads-selection-tui-confirm-keys = Y Anwenden   Esc Zurück

downloads-selection-tui-read-keys = Hoch/Runter Blättern   X Leeren   Esc Zurück

downloads-selection-tui-pending-keys = Hoch/Runter Blättern   Esc Zurück

downloads-selection-tui-offline = Erneuern Sie die Verbindung und warten Sie vor dem Senden auf die Profilwiederherstellung.

downloads-selection-tui-empty = Keine Downloads markiert. Kehren Sie zurück und markieren Sie die gewünschten Zeilen mit der Leertaste.

downloads-selection-cli-help = Eine Aktion für bestimmte Auftragsrevisionen prüfen. Ohne --apply wird nichts gesendet.

downloads-selection-cli-targets = 1 bis 32 verschiedene Einträge UUID@REV in Verarbeitungsreihenfolge.

downloads-selection-cli-apply = Genau die geprüften Revisionen einmal senden. Einzelne Zeilen können fehlschlagen.

downloads-selection-cli-preview = Lokale Prüfung. Wiederholen Sie zum Senden genau diese Argumente mit --apply.

downloads-gui-start-title = Dein erster Download

downloads-gui-start-caption = Ziehe einen Link hierher oder füge eine URL ein.

downloads-gui-paste = Link einfügen

downloads-gui-keys = Tastenkürzel

downloads-gui-active = Aktiv

downloads-gui-activity = Aktivität

downloads-gui-files = Dateien

downloads-gui-origins = Quellen

downloads-gui-job-options = Optionen

downloads-gui-all-actions = Aktionen suchen

downloads-gui-clear-search = Filter löschen

downloads-gui-global-speed = Gesamtgeschwindigkeit

downloads-gui-protocols = Weitere Protokolle

downloads-gui-close-notice = Die Übertragungen laufen nach dem Schließen dieses Fensters weiter.
