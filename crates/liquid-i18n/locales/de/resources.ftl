## Resources. Missing translations use the English catalog.

resources-common-conflict = Ein anderer Client hat die Ressourcen geändert. Vergleichen Sie die aktuellen Werte und aktualisieren Sie die Revision vor dem Speichern. Ihr Entwurf bleibt erhalten. Code: { $code }

resources-common-invalid-limits = Geben Sie 1 bis 64 Aufträge, Datenströme oder Schreiber je Volume und eine Rate von höchstens 1 TiB/s oder keine eigene Grenze an. Korrigieren Sie die Felder vor dem Speichern. Code: { $code }

resources-common-invalid-quotas = Jedes logische Kontingent muss zwischen 65536 Byte und 1 TiB liegen. Beim Senken bleiben vorhandene Reservierungen und Dateien erhalten. Code: { $code }

resources-common-quota-exceeded = Ein logisches Kontingent blockiert diesen Vorgang. Prüfen Sie Nutzung und Reservierungen. Erhöhen Sie das Kontingent oder entfernen Sie gezielt Datensätze unter Beibehaltung ihrer Dateien. Code: { $code }

resources-common-revision = Revision: { $value }

resources-common-active = Aktive Aufträge: { $value }

resources-common-global-streams = Globale Datenströme: { $value }

resources-common-host-streams = Datenströme je Host: { $value }

resources-common-writers = Schreiber je Volume: { $value }

resources-common-global-rate = Globale Rate: { $value }

resources-common-host-rate = Rate je Host: { $value }

resources-common-quota-revision = Kontingentrevision: { $value }

resources-common-job-json = Auftrags-JSON: { $value } B

resources-common-metadata = Metadaten: { $value } B

resources-common-ledger = Wiederaufnahmeprotokoll: { $value } B

resources-common-events = Ereignisse: { $value } B

resources-home-title = Profileinstellungen

resources-home-scope = Gemeinsame Einstellungen für Desktop und Terminal. Beim Navigieren bleiben Entwürfe erhalten. Änderungen werden beim Speichern wirksam.

resources-home-draft = Gespeicherter Entwurf: { $name }

resources-home-resume = Bearbeitung fortsetzen

resources-home-discard = Diese lokale Änderung verwerfen

resources-home-transfer = Übertragung

resources-home-defaults = Globale Standardwerte r{ $revision } · { $mode } · Bis zu { $streams } Datenströme

resources-home-transfer-scope = Vorgaben und Verzeichnis für neue Downloads. Bereits angenommene Downloads und Stapel behalten ihre Optionen.

resources-home-edit-defaults = Globale Standardwerte bearbeiten

resources-home-profiles = Übertragungsprofile

resources-home-profiles-summary = Gespeicherte Profile: { $count }. Warteschlangen können diese Vorgaben wiederverwenden und einzelne Felder erben.

resources-home-manage-profiles = Profile verwalten

resources-home-resources = Ressourcen

resources-home-limits = Grenzen r{ $revision } · { $jobs } aktive Aufträge · { $streams } globale Datenströme · { $writers } Schreiber je Volume

resources-home-resources-scope = Grenzen für Aufträge, Datenströme, Schreiber und Rate sowie beobachtete logische Speichernutzung. Senken Sie die Zahl aktiver Aufträge, laufen aktuelle Downloads weiter und die nächsten warten.

resources-home-open-resources = Gemeinsame Ressourcen anzeigen

resources-tui-options-per-field = Optionen je Feld

resources-tui-profile-limits = Profilgrenzen

resources-tui-mirrors = Spiegelserver

resources-tui-transfer-policy = Übertragungsvorgaben

resources-tui-mode-keep-inherit-value = Modus: keep/inherit/Wert

resources-tui-streams-keep-inherit-1-64 = Datenströme: keep, inherit oder 1 bis 64

resources-tui-rate-keep-inherit-0 = Rate: keep, inherit oder Wert ab 0

resources-tui-mode-inherit-value = Modus: inherit/Wert

resources-tui-streams-inherit-1-64 = Datenströme: inherit oder 1 bis 64

resources-tui-rate-inherit-0 = Rate: inherit oder Wert ab 0

resources-tui-empty = leer

resources-tui-supplied = angegeben

resources-tui-waiting-for-confirmation = Bestätigung ausstehend…

resources-tui-prepare-ctrl-g-previews = [ Vorbereiten, Strg+G für Vorschau ]

resources-tui-apply-list-empty-clears = [ Liste anwenden, leer lassen zum Löschen ]

resources-tui-apply = [ Anwenden ]

resources-tui-refresh-revision-keep-fields = [ Revision aktualisieren und Felder beibehalten ]

resources-tui-discard-edits-reload-observed = [ Änderungen verwerfen und gelesene Werte neu laden ]

resources-tui-up-down-tab-choose-enter-open = Pfeil hoch/runter/Tab Wählen  Eingabe Öffnen

resources-tui-transfer-defaults = Standardwerte für Übertragungen

resources-tui-new-downloads-accepted-jobs-keep-their-options = Neue Downloads. Angenommene Aufträge behalten ihre Optionen.

resources-tui-transfer-profiles = Übertragungsprofile

resources-tui-reusable-recipes-selected-by-queues = Wiederverwendbare Vorgaben für Warteschlangen.

resources-tui-resources = Ressourcen

resources-tui-shared-limits-and-observed-logical-usage = Gemeinsame Grenzen und erfasste logische Nutzung.

resources-tui-shared-daemon-settings = Gemeinsame Daemoneinstellungen

resources-tui-individual-metadata-limits = Einzelgrenzen für Metadaten

resources-tui-incompatible-limits-use-the-same-version = Inkompatible Grenzen. Verwenden Sie dieselbe Version.

resources-tui-per-item-technical-limits-read-only-here = Technische Grenzen je Element, hier nur lesbar.

resources-tui-global-byte-quotas-and-reservations-apply-per = Globale Bytekontingente und Reservierungen gelten je Speicherbereich und getrennt von diesen Grenzen.

resources-tui-storage-quotas = Speicherkontingente

resources-tui-quota-revision = Kontingentrevision

resources-tui-over-quota = | KONTINGENT ÜBERSCHRITTEN

resources-tui-used-reserved-committed-quota-in-logical-bytes = Genutzt + reserviert = gebunden / Kontingent, in logischen Byte.

resources-tui-lowering-quotas-preserves-reservations-and-active-downloads = Niedrigere Kontingente erhalten Reservierungen und aktive Downloads. Neue Aufnahmen oder Erweiterungen können warten oder abgelehnt werden.

resources-tui-new-acceptance-pre-reserves-up-to-540672 = Eine neue Aufnahme reserviert vorab bis zu 540672 B JSON und 65536 B Metadaten. Ein kleines Kontingent kann sie verhindern.

resources-tui-events-are-pruned-by-bytes-and-a = Ereignisse werden anhand der Bytezahl und eines Fensters von 1024 Ereignissen bereinigt. Sie haben keine dauerhafte Reservierung.

resources-tui-retire-records-to-free-metadata-or-raise = Entfernen Sie Datensätze, um Metadaten freizugeben, oder erhöhen Sie das Kontingent. Liquid löscht keine Dateien automatisch.

resources-tui-observed-logical-use = Erfasste logische Nutzung

resources-tui-current-observation = Aktueller Messstand

resources-tui-last-observation-refresh = Letzter Messstand, Aktualisierung erforderlich

resources-tui-no-observation-connect-to-the-daemon = Keine Messung. Verbinden Sie sich mit dem Daemon.

resources-tui-invalid-counters-refresh-the-connection = Ungültige Zähler. Erneuern Sie die Verbindung.

resources-tui-accounting-revision = Revision der Abrechnung

resources-tui-other-metadata = Weitere Metadaten

resources-tui-retained-jobs = Gespeicherte Aufträge

resources-tui-anchors = Anker

resources-tui-accepted-requests = Angenommene Anfragen

resources-tui-retired-jobs = Entfernte Aufträge

resources-tui-ledger-blocks = Blöcke des Wiederaufnahmeprotokolls

resources-tui-ledger-generations = Generationen des Wiederaufnahmeprotokolls

resources-tui-event-count = Anzahl der Ereignisse

resources-tui-text-utf-8-integer-8-logical-b = TEXT: UTF-8. INTEGER: 8 logische Byte.

resources-tui-observed-logical-counts-quotas-and-reservations-are = Erfasste logische Mengen. Kontingente und Reservierungen gelten je Speicherbereich.

resources-tui-not-disk-size-db-wal-indexes-backups = Ohne physische Größe, DB/WAL, Indizes, Sicherungen und RSS.

resources-tui-downloaded-file-payload-bytes-are-outside-these = Die Nutzdaten heruntergeladener Dateien zählen hier nicht mit.

resources-tui-revision-refreshed-four-fields-kept = Revision aktualisiert, vier Felder beibehalten.

resources-tui-wait-for-resource-confirmation-fields-are-kept = Warten Sie auf die Ressourcenbestätigung. Die Felder bleiben erhalten.

resources-tui-refresh-the-daemon-observation-before-applying = Aktualisieren Sie die Daten des Daemons vor dem Anwenden.

resources-tui-quotas-changed-compare-and-refresh-the-revision = Die Kontingente haben sich geändert. Vergleichen Sie die Werte und aktualisieren Sie die Revision. Der Entwurf bleibt erhalten.

resources-tui-use-whole-bytes-from-65536-to-1099511627776 = Geben Sie je Speicherbereich eine ganze Zahl von 65536 bis 1099511627776 Byte an.

resources-tui-refresh-revision = [ Revision aktualisieren ]

resources-tui-discard-edit = [ Änderung verwerfen ]

resources-tui-compare-baseline-current-edited = [ Ursprüngliche, aktuelle und bearbeitete Werte vergleichen ]

resources-tui-lowering-preserves-credit-no-file-deletion = Beim Senken bleiben reserviertes Guthaben und Dateien erhalten.

resources-tui-events-b = Ereignisse (B)

resources-tui-field-mode = Modus

resources-tui-field-stream-ceiling = Datenstromgrenze

resources-tui-field-bytes-per-second = Byte/s (0: unbegrenzt)

resources-tui-field-link-1 = Link 1

resources-tui-field-link-2 = Link 2

resources-tui-field-link-3 = Link 3

resources-tui-field-link-4 = Link 4

resources-tui-field-active-jobs = Aktive Aufträge

resources-tui-field-global-streams = Globale Datenströme

resources-tui-field-host-streams = Datenströme je Host

resources-tui-field-volume-writers = Schreiber je Volume

resources-tui-field-global-rate = Globale Byte/s (0: unbegrenzt)

resources-tui-field-host-rate = Byte/s je Host (0: unbegrenzt)

resources-tui-field-value = { $label }: { $value }

resources-tui-current-value = Aktuell: { $value }

resources-tui-edited-value = Bearbeitet: { $value }

resources-tui-labelled-value = { $label }: { $value }

resources-tui-na = K. A.

resources-tui-bytes = { $value } B

resources-tui-count-limit = { $label }: { $count } / { $limit }

resources-tui-metadata-http-url = HTTP-URL

resources-tui-metadata-strong-etag = Starker ETag

resources-tui-metadata-execution-base = JSON der Ausführungsgrundlage

resources-tui-metadata-legacy-record = Privater Datensatz im alten Format

resources-tui-metadata-transition-growth = Zuwachs bei Übergängen

resources-tui-metadata-private-page = Private Seite

resources-tui-metadata-public-job = Öffentliches Auftrags-DTO

resources-tui-metadata-diagnostic-text = Diagnosetext

resources-tui-metadata-diagnostic-code = Diagnosecode

resources-tui-metadata-metric-reason = Grund der Messung

resources-tui-pool-job-json = Auftrags-JSON

resources-tui-pool-metadata = Metadaten

resources-tui-pool-ledger = Wiederaufnahmeprotokoll

resources-tui-pool-events = Ereignisse

resources-tui-pool-commitment = { $label }: { $used } + { $reserved } = { $committed } / { $quota } B { $over }

resources-tui-active-reservations-count = Aktive Reservierungen: { $active } · Ausstehende Aufnahmen: { $pending }

resources-tui-legacy-reservations-count = Übergänge im alten Format: { $transitions } · Reservierungen für alte Anfragen: { $intents }

resources-tui-quota-caption = Kontingente, Entwurf r{ $revision } / { $observed }
    F2 Nutzung | F3 Grenzen

resources-tui-quota-baseline-current = Ursprünglich: { $base } | Aktuell: { $current }

resources-tui-quota-job-json = Auftrags-JSON (B)

resources-tui-quota-metadata = Metadaten (B)

resources-tui-quota-ledger = Wiederaufnahmeprotokoll (B)

resources-tui-quotas-saved = Speicherkontingente gespeichert.

resources-tui-unexpected-quota-ack = Unerwartete Kontingentbestätigung. Aktualisieren Sie die Revision und prüfen Sie die Werte vor dem erneuten Anwenden. Der Entwurf bleibt erhalten.

resources-gui-accepted-requests-2 = Angenommene Anfragen

resources-gui-active-jobs-1-64 = Aktive Aufträge (1–64)

resources-gui-apply-quotas = Kontingente anwenden

resources-gui-back-keep-draft = Zurück und Entwurf behalten

resources-gui-back-keep-drafts = Zurück und Entwürfe behalten

resources-gui-ctrl-enter-applies-quotas-tab-moves-through-four-fields = Strg+Eingabe wendet die Kontingente an. Tab wechselt zwischen vier Feldern, Vergleich und Aktionen. Esc behält beide Entwürfe.

resources-gui-ctrl-enter-saves-resources-tab-moves-through-the-six = Strg+Eingabe speichert die Ressourcen. Tab wechselt zwischen den sechs Feldern und den Aktionen. Esc behält den Entwurf.

resources-gui-diagnostic-code = Diagnosecode

resources-gui-diagnostic-text = Diagnosetext

resources-gui-discard-edit = Änderung verwerfen

resources-gui-discard-edit-load-current-values = Änderung verwerfen und aktuelle Werte laden

resources-gui-download-limits = Downloadgrenzen

resources-gui-edit-discarded-all-six-fields-now-show-the-current = Änderung verworfen. Alle sechs Felder zeigen die aktuellen Grenzen. Es wurde nichts angewendet.

resources-gui-events-b = Ereignisse (B)

resources-gui-execution-base-json = JSON der Ausführungsgrundlage

resources-gui-four-logical-byte-quotas-from-65536-b-to-1 = Vier Kontingente in logischen Byte, von 65536 B bis 1 TiB. Beim Senken bleiben reservierte Kapazität und aktive Downloads erhalten. Neue Aufnahmen oder Erweiterungen können warten oder abgelehnt werden. Das Entfernen von Datensätzen gibt Metadaten frei und behält die Dateien. Neue Aufnahmen reservieren bis zu 540672 B JSON und 65536 B Metadaten vorab. Ein kleines Kontingent kann sie verhindern. Ereignisse werden nach Bytezahl und in einem Fenster von 1024 Einträgen ohne dauerhafte Reservierung bereinigt. Die Kontingente messen weder physischen freien Platz noch RSS.

resources-gui-global-speed-bytes-s-empty-or-0-for-no = Globale Rate (Byte/s, leer oder 0 für unbegrenzt)

resources-gui-global-streams-1-64 = Globale Datenströme (1–64)

resources-gui-http-url = HTTP-URL

resources-gui-individual-metadata-limits = Einzelgrenzen für Metadaten

resources-gui-job-anchors-2 = Auftragsanker

resources-gui-job-and-anchor-json = JSON der Aufträge und Anker

resources-gui-ledger-blocks = Blöcke des Wiederaufnahmeprotokolls

resources-gui-ledger-generations = Generationen des Wiederaufnahmeprotokolls

resources-gui-legacy-private-record = Privater Datensatz im alten Format

resources-gui-limits-changed-in-another-client-compare-current-values-and = Ein anderer Client hat die Grenzen geändert. Vergleichen Sie die aktuellen Werte und aktualisieren Sie die Revision. Ihr Entwurf bleibt erhalten.

resources-gui-limits-saved-for-all-downloads-in-this-profile = Grenzen für alle Downloads dieses Profils gespeichert.

resources-gui-live-limits-for-all-downloads-in-this-profile-when = Aktuelle Grenzen für alle Downloads dieses Profils. Senken Sie die Anzahl aktiver Aufträge, laufen aktuelle Downloads weiter und die nächsten warten. Die Rate zählt Dateibyte ohne TLS/TCP.

resources-gui-logical-profile-bytes-text-counts-its-original-utf-8 = Logische Byte des Profils: TEXT zählt die ursprünglichen UTF-8-Byte, jeder INTEGER außer NULL zählt 8 Byte. JSON enthält auch entfernte Anker und das Wiederaufnahmeprotokoll weiter gespeicherte ältere Generationen. Die Summe misst weder physischen SQLite-Speicher, Indizes, WAL, Sicherungen, heruntergeladene Dateien noch Speicher/RSS. Logische Kontingente und Reservierungen gelten je Speicherbereich. Siehe Speicherkontingente.

resources-gui-logical-profile-storage-usage = Logische Speichernutzung des Profils

resources-gui-logical-total = Logische Summe

resources-gui-metric-reason = Grund der Messung

resources-gui-n-a = K. A.

resources-gui-no-daemon-observation-yet-connect-the-profile-to-read = Noch keine Daten des Daemons. Verbinden Sie das Profil, um seine Speichernutzung zu lesen.

resources-gui-no-own-cap = keine eigene Grenze

resources-gui-no-valid-storage-observation-yet-the-daemon-will-be = Noch keine gültigen Speicherdaten. Der Daemon wird erneut abgefragt.

resources-gui-other-metadata = Weitere Metadaten

resources-gui-private-page = Private Seite

resources-gui-public-job-dto = Öffentliches Auftrags-DTO

resources-gui-quotas-changed-in-another-client-compare-current-values-and = Ein anderer Client hat die Kontingente geändert. Vergleichen Sie die Werte und aktualisieren Sie die Revision. Die Felder bleiben erhalten.

resources-gui-read-only-individual-technical-limits-for-this-version-these = Schreibgeschützte technische Einzelgrenzen dieser Version. Sie gelten getrennt von den globalen Kontingenten der vier Speicherbereiche. Globale Kontingente und Reservierungen lassen sich unter Speicherkontingente einsehen und bearbeiten.

resources-gui-reconnected-inspect-current-quotas-and-refresh-revision-before-retrying = Verbindung wiederhergestellt. Prüfen Sie die aktuellen Kontingente und aktualisieren Sie die Revision vor einem neuen Versuch. Die Felder bleiben erhalten.

resources-gui-reconnected-review-current-values-and-refresh-the-revision-before = Verbindung wiederhergestellt. Prüfen Sie die aktuellen Werte und aktualisieren Sie die Revision vor dem erneuten Speichern. Die Felder bleiben erhalten.

resources-gui-refresh-revision-keep-fields = Revision aktualisieren und Felder behalten

resources-gui-resources = Ressourcen

resources-gui-resume-ledger = Wiederaufnahmeprotokoll

resources-gui-retained-events = Gespeicherte Ereignisse

resources-gui-retained-records-2 = Gespeicherte Datensätze

resources-gui-retired-records = Entfernte Datensätze

resources-gui-revision-refreshed-edited-fields-are-kept-no-changes-were = Revision aktualisiert. Bearbeitete Felder bleiben erhalten. Es wurde nichts angewendet. Prüfen und speichern Sie die Werte, wenn Sie fertig sind.

resources-gui-revision-refreshed-four-fields-are-kept = Revision aktualisiert. Die vier Felder bleiben erhalten.

resources-gui-shared-resources = Gemeinsame Ressourcen

resources-gui-speed-per-host-bytes-s-empty-or-0-for = Rate je Host (Byte/s, leer oder 0 für unbegrenzt)

resources-gui-storage-observation-is-inconsistent-values-are-unavailable-reconnect-the = Die erfassten Speicherdaten sind widersprüchlich, daher sind die Werte nicht verfügbar. Verbinden Sie das Profil erneut, um sie neu zu lesen.

resources-gui-storage-quotas = Speicherkontingente

resources-gui-storage-quotas-saved-for-this-profile = Speicherkontingente für dieses Profil gespeichert.

resources-gui-storage-usage = Speichernutzung

resources-gui-storage-usage-is-read-only-tab-moves-through-panes = Die Speichernutzung ist schreibgeschützt. Tab wechselt zwischen Bereichen und Zurück. Esc behält den Entwurf der Grenzen.

resources-gui-streams-per-host-1-64 = Datenströme je Host (1–64)

resources-gui-the-revision-changed-fields-are-kept-refreshing-the-revision = Die Revision hat sich geändert. Die Felder bleiben erhalten. Das Aktualisieren der Revision wendet den Entwurf nicht an.

resources-gui-transition-growth = Zuwachs bei Übergängen

resources-gui-use-whole-bytes-from-65536-to-1099511627776-per-pool = Geben Sie je Speicherbereich eine ganze Zahl von 65536 bis 1099511627776 Byte an.

resources-gui-used-reserved-committed-quota-logical-bytes = Genutzt + reserviert = gebunden / Kontingent (logische Byte)

resources-gui-view-download-limits-keep-fields = Downloadgrenzen anzeigen und Felder behalten

resources-gui-view-logical-storage-usage-keep-fields = Logische Speichernutzung anzeigen und Felder behalten

resources-gui-view-storage-quotas-keep-both-drafts = Speicherkontingente anzeigen und beide Entwürfe behalten

resources-gui-waiting-for-resource-confirmation-you-can-view-the-panes = Warten auf die Ressourcenbestätigung. Sie können die Bereiche ansehen. Beide Entwürfe bleiben erhalten.

resources-gui-writers-per-volume-1-64 = Schreiber je Volume (1–64)

resources-gui-byte-value = { $value } B

resources-gui-commitment = { $used } + { $reserved } = { $committed } / { $quota } B

resources-gui-commitment-over = { $used } + { $reserved } = { $committed } / { $quota } B · KONTINGENT ÜBERSCHRITTEN

resources-gui-count-capacity = Aktuelle Mengengrenzen: { $records } gespeicherte Datensätze · { $anchors } Auftragsanker · { $requests } angenommene Anfragen. Anker umfassen auch entfernte Datensätze. Desktop und Terminal teilen diese Grenzen je Profil.

resources-gui-count-value = { $value } / { $maximum }

resources-gui-current-limits = Aktuell r{ $revision }: { $summary }

resources-gui-draft-revision-value = Entwurfsrevision r{ $revision }

resources-gui-invalid-limits-help = Geben Sie ganze Zahlen an: 1 bis 64 Aufträge, Datenströme oder Schreiber je Volume und Raten in Byte/s bis 1 TiB/s. Ein leeres Feld oder 0 hebt die Ratengrenze auf.

resources-gui-job-json = Auftrags-JSON

resources-gui-job-json-bytes = Auftrags-JSON (B)

resources-gui-labelled-value = { $label }: { $value }

resources-gui-last-limits = Zuletzt bekannte Grenzen r{ $revision }: { $summary }

resources-gui-ledger-bytes = Wiederaufnahmeprotokoll (B)

resources-gui-limits-reply-mismatch = Die Antwort passt nicht zur gesendeten Revision und den sechs Werten. Die Anwendung ist unbestätigt. Prüfen Sie die aktuellen Werte und behalten Sie den Entwurf.

resources-gui-limits-summary = Aktiv: { $active } · Globale Datenströme: { $global } · Datenströme/Host: { $host } · Schreiber/Volume: { $writers } · Globale Rate in B/s: { $global-rate } · Rate/Host in B/s: { $host-rate }

resources-gui-metadata-bytes = Metadaten (B)

resources-gui-observation-failed = Daemonstatus konnte nicht aktualisiert werden: { $error }. Der letzte Stand bleibt erhalten und wird erneut abgefragt. Der Entwurf der Grenzen bleibt erhalten.

resources-gui-quota-comparison = Ursprünglich: { $baseline } · Aktuell: { $current }

resources-gui-quota-reply-mismatch = Die Antwort passt nicht zur gesendeten Revision und den vier Kontingenten. Die Anwendung ist unbestätigt. Prüfen Sie die aktuellen Kontingente und behalten Sie den Entwurf.

resources-gui-quota-revisions = Kontingententwurf r{ $draft } · Erfasst { $current }

resources-gui-reservation-counts = Aktive Reservierungen: { $active } · Ausstehende Aufnahmen: { $pending } · Alte Übergänge: { $transitions } · Reservierungen alter Anfragen: { $intents }

resources-gui-revision-value = r{ $revision }

resources-gui-save-resources = Ressourcen speichern

resources-gui-storage-status-current = Speicherstand r{ $revision } · Mit dem Daemonstatus aktualisiert.

resources-gui-storage-status-offline = Speicherstand r{ $revision } · Offline. Der letzte Messstand kann veraltet sein.

resources-gui-storage-status-stale = Speicherstand r{ $revision } · Aktueller Status nicht verfügbar. Der letzte Messstand kann veraltet sein.

resources-gui-strong-etag = Starker ETag

resources-gui-waiting-for-confirmation = Bestätigung ausstehend…

resources-home-observation-current = Aktueller Stand des Daemons. Die folgenden Zusammenfassungen stammen aus derselben Beobachtung.

resources-home-observation-last-known = Letzte bekannte gültige Beobachtung. Sie wurde nicht aktualisiert und kann veraltet sein. Entwürfe bleiben erhalten.

resources-home-observation-unavailable = Noch keine gültigen Daemondaten. Verbinden Sie das Profil, um die Zusammenfassungen seiner Einstellungen zu lesen.

resources-home-observation-value-unavailable = Keine gültige Beobachtung

pc-gui-group = Alle Downloads dieses Profils steuern

pc-gui-schedule-review = Der Zeitplan muss geprüft werden. Neue Starts sind gesperrt. Prüfen oder deaktivieren Sie den Zeitplan. Aktive Aufträge behalten ihren Status.

pc-gui-review-schedule = Zeitplan prüfen

pc-gui-pause-label = Dieses Profil pausieren und ausstehende Schreibvorgänge abwarten

pc-gui-continue-label = Nur die von diesem Profil pausierten Aufträge fortsetzen

pc-gui-refresh = Status aktualisieren

pc-gui-scope = Geltungsbereich

pc-gui-scope-detail = Die Pause blockiert neue Starts und wartet auf die Schreibbarrieren aktiver Aufträge. Beim Fortsetzen bleiben in der Warteschlange gespeicherte Aufträge und Einzelpausen erhalten. Downloads ohne sichere Wiederaufnahme starten nicht neu.

pc-gui-unknown-guidance = Aktualisieren Sie, um dieselbe Anfrage zu prüfen. Das Verwerfen der Nachverfolgung bricht den Daemonvorgang nicht ab.

pc-gui-discard = Nachverfolgung verwerfen

pc-gui-unobserved = Profil: Messstand ausstehend

pc-gui-profile-state = Profil: { $phase }

pc-gui-last-known = { $status } · Zuletzt bekannter Stand

pc-gui-receipt = { $action }: { $phase } · Anfrage { $request } · Erwartete Revision { $revision }

pc-gui-cohort = Revision { $revision } · Einbezogen { $included } · Ausstehend { $pending } · Pausiert { $paused } · Übersprungen { $skipped } · Fortgesetzt { $continued }

appearance-title = Darstellung
appearance-compact = Kompakte Liste
appearance-confirm-exit = Bei aktiven Übertragungen vor dem Schließen fragen
appearance-on = Ein
appearance-off = Aus
appearance-saving = Wird gespeichert…
appearance-failed = Speichern fehlgeschlagen. Verbindung zum Dienst prüfen und erneut versuchen.
appearance-close-remember = Merken und schließen
appearance-close-title = Liquid schließen?
appearance-close-info = Die Übertragungen laufen im Hintergrund weiter. Öffne dieses Profil erneut, um sie zu sehen.
appearance-close-now = Client schließen
appearance-stay = Zurück
appearance-hint = Diese Einstellungen gelten für Desktop und Terminal in diesem Profil.

activity-title = Aktive Übertragungen
activity-open = Eine Kategorie öffnen, um die Aufträge zu sehen.
activity-tools = F10 öffnet die Werkzeuge
activity-count = { $group } · { $count }
activity-recent = Letzte Übertragungen
activity-history-error = Verlauf nur teilweise verfügbar.
activity-all = Alle anzeigen
activity-technical = Technische Details
activity-selected-files = Ausgewählte Dateien
