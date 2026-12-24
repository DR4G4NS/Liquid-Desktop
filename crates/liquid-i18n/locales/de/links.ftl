## Links. Missing translations use the English catalog.

links-common-conflict = Der Stapel hat sich geändert. Aktualisieren Sie seine Revision, behalten Sie den Entwurf und bestätigen Sie erneut. ({ $code })

links-common-invalid-batch = Prüfen Sie Namen, Verzeichnis und Liste. Zulässig sind höchstens 64 KiB und 128 nicht leere Zeilen. ({ $code })

links-common-invalid-url = Verwenden Sie einen direkten HTTP- oder HTTPS-Link ohne Zugangsdaten in der URL. Prüfen Sie diese Zeile vor der Annahme. ({ $code })

links-common-invalid-edit = Die Änderung ließ sich nicht anwenden. Aktualisieren Sie den Stapel und prüfen Sie seine ausstehenden Zeilen. ({ $code })

links-common-unavailable = Der Stapel ist nicht mehr verfügbar. Aktualisieren Sie die Liste. Angenommene Aufträge bleiben erhalten. ({ $code })

links-common-capacity = Eine Grenze für Stapel oder gespeicherte Anfragen ist erreicht. Prüfen Sie gespeicherte Stapel, bevor Sie einen weiteren erstellen. ({ $code })

links-common-entry-accepted = Diese Zeile hat bereits einen angenommenen Auftrag. Öffnen Sie diesen zur Steuerung. Seine Erfassung bleibt erhalten. ({ $code })

links-common-empty-selection = Wählen Sie vor der Annahme des Stapels mindestens eine ausstehende Zeile. ({ $code })

links-common-destination-conflict = Mehrere Einträge verwenden dasselbe Ziel. Benennen Sie einen um oder heben Sie seine Auswahl auf. Dateien werden nicht überschrieben. ({ $code })

links-common-reference = Die angenommene Referenz ließ sich nicht feststellen. Aktualisieren Sie den Stapel, ohne einen Ersatzauftrag zu erstellen. ({ $code })

links-common-queue-unavailable = Die Warteschlange ist nicht mehr verfügbar. Wählen Sie eine andere und prüfen Sie die Optionen vor dem Anwenden. ({ $code })

links-common-input-selection = Wählen Sie 1 bis 8 UTF-8-Textdateien.

links-common-input-path = Wählen Sie eine Datei mit kürzerem Pfad (höchstens 4096 Byte).

links-common-input-regular = Wählen Sie eine reguläre Datei. Verzeichnisse, symbolische Links, Geräte und Pipes lassen sich nicht importieren.

links-common-input-size = Die Eingabe überschreitet 64 KiB. Teilen Sie die Datei oder Auswahl auf.

links-common-input-utf8 = Speichern Sie die Liste als UTF-8-Text. Eine führende BOM ist zulässig.

links-common-input-controls = Geben Sie einen Link je Zeile an, ohne Steuerzeichen außer CR und LF.

links-common-input-lines = Die Eingabe überschreitet 128 nicht leere Zeilen. Teilen Sie die Liste auf.

links-common-input-empty = Die Eingabe enthält keine Linkzeilen. Wählen Sie eine andere Liste.

links-common-input-read = Die Eingabe ließ sich nicht vollständig und unverändert lesen. Prüfen Sie den Zugriff und versuchen Sie es erneut.

links-common-input-cancelled = Import abgebrochen.

links-common-input-busy = Ein Import wird noch abgeschlossen. Warten Sie vor einem weiteren.

links-common-input-file = Datei { $index }: { $message }

links-common-status-accepted = In Warteschlange gespeichert

links-common-status-started = Start angenommen

links-common-status-already-accepted = Bereits angenommen

links-common-status-rejected = Abgelehnt

links-common-duplicate-url = Identischer URL-Text

links-common-duplicate-destination = Gleiches Ziel

links-common-duplicate-entry = Zeile { $id }

links-common-duplicate-job = Auftrag { $id }

links-common-duplicate = { $kind }: { $target }

links-common-public-diagnostic = { $guidance }
    Öffentliche Meldung: { $message }
    Wiederherstellungsschritt: { $action }
    { $notice }

links-common-diagnostic-abbreviated = Öffentliche Diagnose gekürzt. Der private Datensatz bleibt erhalten.

links-cli-input = { $message } ({ $code })

links-cli-queue-required = Geben Sie --queue an, um Stapeloptionen anzupassen.

links-cli-invalid-directory = Ungültiges Verzeichnis.

links-cli-directory-choice = Geben Sie --directory oder --inherit-directory an.

links-cli-directory-required = Geben Sie --directory an.

links-cli-input-worker = Die Eingabe ließ sich innerhalb der Grenzen nicht lesen. Prüfen Sie den Zugriff und versuchen Sie es erneut.

links-cli-edit-required = Geben Sie --output oder --url an.

links-cli-list-empty = Keine Stapel. Verwenden Sie links create oder Links in der TUI.

links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }

links-cli-batch = { $id }  r{ $revision }  { $name }

links-cli-snapshot = Stapelstand: { $queue } r{ $revision } / { $mode } / { $streams } / { $origin }

links-cli-directory = Verzeichnis: { $path }

links-cli-retired = Annahme entfernt: { $id } r{ $revision }. Die ursprüngliche Erfassung bleibt erhalten und stellt keinen aktuellen Auftrag dar.

links-cli-pending-options-only = Die aktuelle Stapelkonfiguration beschreibt nur ausstehende Einträge. Sie belegt keine früheren Auftragsoptionen.

links-cli-pending-queue = Angewendete Warteschlange für ausstehende Zeilen: { $queue } / { $priority }

links-cli-origins = Vorgaben: { $policy } · Verzeichnis: { $directory }

links-cli-entry = { $id } [{ $selected }] { $name }  { $source }

links-cli-size-unknown = Größe unbekannt

links-cli-size = Erfasste Größe in Byte: { $bytes }

links-cli-job = Angenommener Auftrag: { $id }

links-cli-current = Aktueller Auftrag: { $id } r{ $revision } / { $state }

links-cli-current-options = Aktuelle Optionen: { $mode } / { $streams } / { $rate }

links-cli-current-queue = Aktuelle Warteschlange: { $queue } / { $priority }

links-cli-current-unavailable = Aktuelle Optionen nicht verfügbar. Die ursprüngliche Erfassung belegt sie nicht.

links-cli-result = Zeile { $id }: { $status }

links-cli-removed = Stapel entfernt, Aufträge und Dateien beibehalten: { $id }

links-cli-capture-path = Ziel der ursprünglichen Erfassung: { $path }

links-cli-current-path = Aktuelles Ziel: { $path }

links-cli-pending-path = Ziel der ausstehenden Zeile: { $path }

links-gui-one-link-per-line-pasting-does-not-start-downloads = Ein Link je Zeile. Einfügen startet keine Downloads.

links-gui-package-name = Stapelname

links-gui-existing-destination-directory = Vorhandenes Zielverzeichnis

links-gui-utf-8-file-path = Pfad zur UTF-8-Datei

links-gui-leave-empty-to-keep-the-private-link = Leer lassen, um den privaten Link zu behalten

links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = Ein Stapel erlaubt höchstens 64 KiB Text ohne NUL-Zeichen. Kürzen Sie die Eingabe.

links-gui-batch-prepared-for-review-no-downloads-have-been-started = Stapel zur Prüfung vorbereitet. Keine Downloads gestartet.

links-gui-review-changes-saved = Änderungen an der Prüfung gespeichert.

links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = Optionen für ausstehende Einträge gespeichert. Angenommene Aufträge behalten ihre Konfiguration.

links-gui-batch-restored-from-the-daemon = Stapel aus dem Daemon wiederhergestellt.

links-gui-batch-removed-jobs-and-files-are-kept = Stapel entfernt. Aufträge und Dateien bleiben erhalten.

links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = Der Daemon lieferte nicht die erwartete Prüfansicht. Laden Sie den Stapel neu.

links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = Warten Sie auf den laufenden Vorgang oder speichern bzw. verwerfen Sie die Änderung vor dem Import. Die Erfassung bleibt erhalten.

links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = Wählen Sie höchstens acht UTF-8-Linkdateien. Es wurde keine geladen.

links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = Dateien werden im Hintergrund gelesen. Der Import bereitet den Text vor. Prüfen speichert den Stapel.

links-gui-enter-a-utf-8-file-path-with-one-link-per-line = Geben Sie den Pfad zu einer UTF-8-Linkliste oder einer Metalink-4-Datei ein.

links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = Bestätigen oder verwerfen Sie die Stapeloptionen vor dem Import. Die Erfassung bleibt erhalten.

links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = Speichern oder verwerfen Sie die Eintragsänderung vor dem Import. Die Erfassung bleibt erhalten.

links-gui-import-utf-8-link-files = UTF-8-Linkdateien importieren

links-gui-could-not-open-the-picker-use-enter-path-to-load-a = Die Dateiauswahl ließ sich nicht öffnen. Verwenden Sie Pfad eingeben, um eine Datei zu laden.

links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = Import abgebrochen. Sie können die Erfassung bearbeiten. Falls das System den Lesevorgang noch abschließt, warten Sie vor einem weiteren Import.

links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = Die Erfassung wurde während des Lesens geändert. Die Änderung bleibt erhalten. Importieren Sie zur Prüfung erneut.

links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = Schließen Sie die Anfrage ab oder speichern bzw. verwerfen Sie die Änderung, bevor Sie einen weiteren Stapel einfügen. Die vorherige Erfassung bleibt erhalten.

links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = Die vorhandene Erfassung verwendet andere Warteschlangen-, Vererbungs- oder Übertragungsvorgaben und bleibt erhalten. Der eingehende Text wurde nicht gespeichert. Prüfen oder leeren Sie die Erfassung und kopieren bzw. fügen Sie die Links mit den Optionen für das Hinzufügen erneut ein.

links-gui-paste-prepared-for-review-the-single-download-form-is-kept = Eingefügter Text zur Prüfung vorbereitet. Das Formular für den Einzeldownload bleibt erhalten.

links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = Die kombinierte Erfassung überschreitet 64 KiB. Die bisherige Eingabe bleibt erhalten. Kürzen oder ersetzen Sie den Text unter Links.

links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = Der Eintrag hat ungespeicherte Änderungen. Speichern oder verwerfen Sie sie vor dem Verlassen.

links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = Geben Sie Links, Stapelnamen und ein vorhandenes Verzeichnis an. Der Text darf bis zu 64 KiB umfassen.

links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = Keine ausstehenden Einträge mehr oder geänderte Stapelidentität. Die bearbeitete Auswahl bleibt erhalten. Es wurde nichts angewendet.

links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = Lokale Auswahl beibehalten. Die Prüfung hält ihre Werte im Daemon fest. Es wurde noch nichts heruntergeladen.

links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = Der Stapel hat sich während der Auswahl geändert. Öffnen und prüfen Sie ihn erneut. Es wurde keine Option angewendet.

links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = Wählen Sie General oder eine andere Warteschlange zur Neukonfiguration. Die vorherige Prüfung bleibt erhalten.

links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = Die Bestätigung passt nicht mehr zum Stapel oder kein Eintrag steht mehr aus. Prüfen Sie den Stapel erneut.

links-gui-save-or-discard-the-edit-before-changing-entries = Speichern oder verwerfen Sie die Änderung vor dem Wechsel des Eintrags.

links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = Geben Sie einen Dateinamen ohne Trennzeichen und ein vorhandenes Verzeichnis an. Der Daemon prüft das Ziel.

links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = Speichern oder verwerfen Sie die Eintragsänderung vor der Annahme des Stapels.

links-gui-save-or-discard-the-edit-before-removing-the-batch = Speichern oder verwerfen Sie die Änderung vor dem Entfernen des Stapels.

links-gui-custom-policy-for-pending-entries = Eigene Vorgaben für ausstehende Einträge

links-gui-stream-ceiling-1-64 = Datenstromgrenze (1–64)

links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = Rate in Byte/s (leer oder 0 für keine eigene Grenze)

links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = Die eigenen Vorgaben sind unvollständig oder ungültig. Korrigieren Sie die Felder vor der Bestätigung.

links-gui-custom-policy = Eigene Vorgaben

links-gui-confirm-pending-entry-options = Optionen für ausstehende Einträge bestätigen

links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = Ein anderer Client hat den Stapel geändert. Behalten Sie die bisherigen Optionen, laden Sie die Prüfung neu und wählen Sie erneut. Diese Bestätigung wird nicht angewendet.

links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = Die Verzeichnisse ALLER ausstehenden Einträge werden ERSETZT, auch eigene Verzeichnisse. Alle Dateinamen bleiben erhalten. Angenommene Einträge und ihre Dateien bleiben unverändert.

links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = Ziel und Zielherkunft bleiben für JEDE Zeile erhalten. Nur Warteschlange, Priorität und Vorgaben ausstehender Einträge ändern sich.

links-gui-no-directory-choose-again = Kein Verzeichnis: erneut wählen

links-gui-keep-previous-options = Bisherige Optionen behalten

links-gui-refresh-revision-preview-keep-fields = Revision und Vorschau aktualisieren und Felder behalten

links-gui-import-files = Dateien importieren…

links-gui-enter-path = Pfad eingeben

links-gui-append-to-capture = An Erfassung anhängen

links-gui-replace-capture = Erfassung ersetzen

links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = Importieren Sie UTF-8-Linklisten oder ein Metalink-4-Dokument. Grenzen: 64 KiB und 128 Einträge.

links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = Erfolgreiches Laden ersetzt den erfassten Text. Bei Abbruch oder Fehler bleibt der bisherige Text erhalten.

links-gui-link-file = Linkdatei

links-gui-load-file = Datei laden

links-gui-no-directory = Kein Verzeichnis

links-gui-destination-directory = Zielverzeichnis

links-gui-prepare-a-batch = Stapel vorbereiten

links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = Fügen Sie einen Link je Zeile ein, höchstens 128 Einträge und 64 KiB. Prüfen speichert den Entwurf ohne Download. Die Größen sind noch unbekannt.

links-gui-package = Stapel

links-gui-batch-links-one-per-line = Stapellinks, einer je Zeile

links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = Der eingefügte Text überschreitet 64 KiB oder enthält NUL. Es wurde nichts eingefügt. Kürzen Sie den Text.

links-gui-review-batch = Stapel prüfen

links-gui-batch-queue-and-inheritance = Stapelwarteschlange und Vererbung…

links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = Warteschlange, Vorgaben oder globale Grundlage haben sich geändert. Fordern Sie eine neue Vorschau an. Text, Name, Verzeichnis und Wiederholungsschlüssel bleiben erhalten.

links-gui-saved-batches = Gespeicherte Stapel

links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = Vorbereitete Stapel erscheinen hier und lassen sich mit jedem Client dieses Profils erneut öffnen.

links-gui-reopen = Erneut öffnen

links-gui-record-not-observed-reload = Datensatz nicht erfasst. Neu laden.

links-gui-unknown-size = Größe unbekannt

links-gui-edit = Bearbeiten

links-gui-batch-entries = Stapeleinträge

links-gui-edit-selected-entry = Ausgewählten Eintrag bearbeiten

links-gui-back-to-entries = Zurück zu Einträgen

links-gui-invalid-origin-correct-this-entry-s-link = Ungültiger Ursprung. Korrigieren Sie den Link dieses Eintrags.

links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = Die textlichen Übereinstimmungen belegen keine identischen Inhalte. Beide Einträge können mit verschiedenen Zielen erhalten bleiben. Keiner wird stillschweigend übersprungen.

links-gui-replace-link-optional = Link ersetzen (optional)

links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = Leer lassen, um den privaten Link zu behalten. Der Daemon prüft den Ersatzlink. Hier erscheint nur der aktuelle Ursprung.

links-gui-save-entry-changes = Eintragsänderungen speichern

links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = Es gibt ungespeicherte Änderungen. Die Stapelannahme verwendet nur den gespeicherten Prüfstand.

links-gui-discard-local-edit = Lokale Änderungen verwerfen

links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = Der Auftragsdatensatz wurde entfernt. Die Felder zeigen die ursprüngliche Erfassung des Stapels. Dateien blieben erhalten. Dieser Beleg startet keinen Auftrag und stellt keinen wieder her.

links-gui-view-receipt-in-library = Beleg in der Bibliothek anzeigen

links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = Dieser Eintrag hat bereits einen Auftrag. Änderungen an der Stapelprüfung ändern oder duplizieren seine Datei nicht.

links-gui-open-job-in-downloads = Auftrag unter Downloads öffnen

links-gui-job-record = Auftragsdatensatz

links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = Prüfen Sie den Auftrag per UUID oder laden Sie den Stapel neu, um den aktuellen Datensatz abzurufen. Die Erfassung bleibt erhalten und kein weiterer Download startet.

links-gui-batches-new = Stapel / Neu

links-gui-save-or-discard-the-edit-before-returning-to-batches = Speichern oder verwerfen Sie die Änderung, bevor Sie zu den Stapeln zurückkehren.

links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = Diese Optionen sind gespeichert. Änderungen an einer Warteschlange ändern den Stapel nicht. Neu konfigurieren übernimmt eine neue Revision nur für ausstehende Einträge.

links-gui-select-all = Alle auswählen

links-gui-deselect-all = Auswahl aufheben

links-gui-remove-batch = Stapel entfernen…

links-gui-reconfigure-pending-queue-and-options = Warteschlange und Optionen ausstehender Einträge neu konfigurieren…

links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = Ein anderer Client hat den Stapel geändert. Lokale Änderungen bleiben erhalten. Beim Neuladen werden diese Felder durch den aktuellen Prüfstand ersetzt.

links-gui-confirm-remove-this-batch = Entfernen dieses Stapels bestätigen

links-gui-keep-batch = Stapel behalten

links-gui-save-selected-in-queue = Auswahl in der Warteschlange speichern

links-gui-add-and-start-selected = Auswahl hinzufügen und starten

links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = Speichern übernimmt neue Einträge ohne Start. Hinzufügen und starten startet auch ihre bereits angenommenen, zurückgestellten Aufträge. Andere angenommene Aufträge starten nicht erneut.

links-gui-links-and-batches = Links und Stapel

links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = Warten auf die Bestätigung des Daemons. Die Anfrage bleibt erhalten. Senden Sie keinen weiteren Vorgang.

links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = Lokaler Lesevorgang läuft. Sie können unter Downloads Aufträge steuern. Die Erfassung bleibt bis zum Abschluss erhalten.

links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = Das System beendet den abgebrochenen Lesevorgang. Die Erfassung ist bearbeitbar. Ein weiterer Import wartet auf den Abschluss.

links-gui-cancel-read = Lesen abbrechen

links-gui-retry-the-same-request = Dieselbe Anfrage wiederholen

links-gui-pending-entry-options = Optionen für ausstehende Einträge

links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = General · Ausdrücklich gespeicherte Optionen für ausstehende Einträge. Sie belegen keine früheren Vorgaben angenommener Aufträge.

links-gui-review-updated = Prüfansicht aktualisiert.

links-gui-included = eingeschlossen

links-gui-excluded = ausgeschlossen

links-gui-included-2 = Eingeschlossen

links-gui-include = Einschließen

links-gui-captured-file-name = Erfasster Dateiname

links-gui-file-name = Dateiname

links-gui-captured-directory = Erfasstes Verzeichnis

links-gui-this-entry-s-directory = Verzeichnis dieses Eintrags

links-gui-discard-edit-and-reload = Änderung verwerfen und neu laden

links-gui-reload-review = Prüfansicht neu laden

links-gui-import-complete = { $files ->
        [one] Eine Datei importiert. Prüfen Sie den Text und wählen Sie Stapel prüfen. Es wurden keine Downloads gestartet.
       *[other] { $files } Dateien importiert. Prüfen Sie den Text und wählen Sie Stapel prüfen. Es wurden keine Downloads gestartet.
    }

links-gui-submission-summary = Neu angenommen: { $accepted } · Gestartet: { $started } · Bereits angenommen: { $existing } · Zu korrigieren: { $rejected }

links-gui-no-own-cap-aggregate = Keine eigene Grenze. Gemeinsame Grenzen gelten weiterhin.

links-gui-policy-summary = { $mode } · höchstens { $streams } Datenströme · { $rate }

links-gui-retired-receipt = Datensatz entfernt · { $id } · r{ $previous } → r{ $revision } · Beleg { $sequence }

links-gui-job-details = Auftragsdatensatz r{ $revision } · { $state } · { $policy } · { $destination }

links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }

links-gui-with-sources = { $summary } · { $sources }

links-gui-batch-placement = Optionen ausstehender Einträge · { $queue } · Revision r{ $revision } · { $priority } · { $origin } · { $policy } · Verzeichnis: { $directory }

links-gui-retired-provenance = { $receipt } · Erfasster Link und Ziel bleiben erhalten. Frühere Warteschlange und Vorgaben lassen sich nicht überprüfen.

links-gui-unobserved-provenance = UUID { $id } · Erfasster Link und Ziel bleiben erhalten. Ohne aktuellen Datensatz lassen sich angewendete Warteschlange und Vorgaben nicht prüfen. Prüfen Sie die UUID oder laden Sie neu.

links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · Vorgaben: { $policy } · Ziel: { $directory }

links-gui-reconfigure-title = Stapel „{ $name }“ r{ $revision } neu konfigurieren

links-gui-configure-scope = Gilt für { $pending } ausstehende Einträge, ob ausgewählt oder nicht. Die { $accepted } angenommenen Einträge behalten ihre Aufträge und Optionen.

links-gui-new-directory-value = Neues Verzeichnis: { $directory }

links-gui-apply-pending = Auf { $pending } ausstehende Einträge anwenden

links-gui-inherited-directory-value = Geerbtes Warteschlangenverzeichnis: { $directory }

links-gui-batch-counts = { $entries } Einträge · { $accepted } angenommen

links-gui-reopen-name = Stapel { $name } erneut öffnen

links-gui-state-size = { $state } · { $size }

links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }

links-gui-toggle-row = Einbeziehung der Zeile { $id } umschalten

links-gui-source-destination = { $source } · { $destination }

links-gui-entry-heading = Eintrag { $id }

links-gui-captured-origin-value = Erfasster Ursprung: { $origin }

links-gui-origin-value = Ursprung: { $origin }

links-gui-selected-count = { $selected } ausgewählt / { $total } · Gesamtplatzbedarf unbekannt

links-gui-remove-title = Stapel „{ $name }“ entfernen

links-gui-remove-consequence = { $accepted } angenommene Aufträge bleiben erhalten. Nur der Stapeldatensatz wird entfernt. Aufträge und Dateien bleiben bestehen.

links-gui-observation-unavailable = Keine aktuellen Linkdaten. Die lokale Erfassung bleibt erhalten. Warten Sie auf gültige Daemondaten, bevor Sie Änderungen prüfen oder anwenden.

links-gui-observation-last-known = Zuletzt bekannte Stapel und Warteschlangen. Erfassung und Änderungen bleiben erhalten. Warten Sie auf aktuelle Daemondaten, bevor Sie Änderungen anwenden.

links-tui-the-capture-changed-loaded-text-was-not = Die Erfassung hat sich geändert. Der geladene Text wurde nicht angewendet. Importieren Sie erneut.

links-tui-tab-action-arrows-space-change-enter-apply = Tab Aktion | Pfeile/Leertaste Ändern
    Eingabe Anwenden | Esc Zurück

links-tui-reading-esc-cancel-d-downloads-ctrl-c = Lesen, Esc Abbrechen | d Downloads
    Strg+C Beenden

links-tui-waiting-esc-downloads-ctrl-c-quit = Warten, Esc Downloads | Strg+C Beenden

links-tui-f2-esc-back-up-down-scroll = F2/Esc Zurück  Hoch/Runter Blättern

links-tui-up-down-pageup-pagedown-scroll-j-job = Hoch/Runter/Bild auf/Bild ab Blättern
    j Auftrag | Esc/Eingabe Zurück

links-tui-g-confirm-pending-options-esc-enter-back = g Ausstehende Optionen bestätigen
    Esc/Eingabe Zurück ohne Anwenden

links-tui-n-new-f-import-enter-open-d = n Neu | f Importieren | Eingabe Öffnen
    d Downloads

links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Eingabe Feld | Strg+G Warteschlange
    Strg+O Vorgaben  F2 Quellen  Esc Stapel

links-tui-tab-action-enter-line-button-esc-back = Tab Aktion | Eingabe Zeile/Schaltfläche
    Esc Zurück | Strg+U Pfade leeren

links-tui-space-mark-all-none-e-edit-v = Leertaste Markieren  */- Alle/Keine  e Bearbeiten  v Optionen
    Strg+G Warteschlange  Strg+O Vorgaben  f Importieren
    h Speichern  i Starten  j Auftrag  x Entfernen  H Bibliothek

links-tui-tab-field-enter-apply-blank-url-keeps = Tab Feld | Eingabe Anwenden | URL leer = behalten | Esc Zurück

links-tui-h-confirm-save-esc-back = h Speichern bestätigen | Esc Zurück

links-tui-i-confirm-start-esc-back = i Start bestätigen | Esc Zurück

links-tui-x-confirm-remove-batch-only-esc-back = x Nur Stapel entfernen bestätigen | Esc Zurück

links-tui-capture-values-and-sources = Werte und Quellen der Erfassung

links-tui-last-preview-draft-changed = Letzte Vorschau, Entwurf geändert

links-tui-no-daemon-values-ctrl-g-previews = Keine Daemonwerte. Strg+G zeigt die Vorschau.

links-tui-0-no-job-cap-global-host-caps = 0 hebt die Auftragsgrenze auf. Globale, Host- und Warteschlangengrenzen bleiben bestehen.

links-tui-all-pending-including-edited-paths-names-kept = ALLE ausstehenden Einträge, auch bearbeitete Pfade.
    Namen und angenommene Einträge bleiben erhalten.
    Ihr Verzeichnis wird durch das der Warteschlange ersetzt.

links-tui-options-of-all-pending-entries-only-each = Nur Optionen ALLER ausstehenden Einträge.
    Jedes Ziel und seine Herkunft bleiben erhalten.
    Angenommene Einträge und Aufträge bleiben bestehen.

links-tui-applied-queue = Angewendete Warteschlange

links-tui-priority = Priorität

links-tui-policy = Richtlinie

links-tui-directory = Verzeichnis

links-tui-captured-destination = Erfasstes Ziel

links-tui-captured-origin = Erfasster Ursprung

links-tui-previous-applied-options-are-not-verifiable-from = Frühere angewendete Optionen lassen sich aus dieser Erfassung nicht prüfen. Die aktuelle Stapelkonfiguration beschreibt nur ausstehende Einträge.

links-tui-retired-acceptance = Entfernte Annahme

links-tui-original-capture-data-not-current-job-options = Daten der ursprünglichen Erfassung ohne aktuelle Auftragsoptionen. Dieser Eintrag bleibt angenommen und erstellt keinen neuen Download.

links-tui-accepted-actual-job-options-j-opens-effective = Angenommen: tatsächliche Auftragsoptionen. j öffnet die wirksamen Auftragsvorgaben.

links-tui-refresh-batch-or-press-j-to-inspect = Aktualisieren Sie den Stapel oder prüfen Sie dieselbe UUID mit j. Dieser Eintrag bleibt angenommen.

links-tui-links-one-per-line-64kib = Links: einer je Zeile, 64 KiB

links-tui-inherited-directory-field-unused = Geerbtes Verzeichnis (Feld unbenutzt)

links-tui-package-batch = Stapel

links-tui-create-review-no-transfer = [ Prüfung ohne Übertragung anlegen ]

links-tui-import-files = [ Dateien importieren… ]

links-tui-utf-8-files-up-to8-one-per = Linklisten, Metalink 4

links-tui-reading-files-capture-is-kept = Dateien werden gelesen, Erfassung bleibt erhalten

links-tui-esc-cancel-read = [ Esc Lesen abbrechen ]

links-tui-d-downloads-read-in-background = d Downloads, Lesen im Hintergrund

links-tui-no-batches-n-new-or-paste-links = Keine Stapel. n Neu oder Links einfügen.
    Vor dem Start prüfen.

links-tui-batch = Stapel

links-tui-selected = Ausgewählt

links-tui-full-destination-name = Vollständiger Zielpfad/Name

links-tui-new-url-blank-keeps = Neue URL (leer zum Behalten)

links-tui-stored-url-stays-private-change-destination-to = Die gespeicherte URL bleibt privat.
    Ziel ändern, um beide zu behalten.

links-tui-apply-revision = [ Revision anwenden ]

links-tui-remove-batch-only = Nur Stapel entfernen

links-tui-save-selected = Auswahl speichern

links-tui-start-selected = Auswahl starten

links-tui-jobs-and-files-are-preserved = Aufträge und Dateien bleiben erhalten.

links-tui-duplicates-are-literal-evidence-not-identity-go = Duplikate zeigen eine textliche Übereinstimmung ohne Nachweis identischer Inhalte. Kehren Sie zurück, um beide mit unterschiedlichen Zielen zu behalten. Ablehnungen werden je Zeile gemeldet. Größe unbekannt.

links-tui-size-unknown = Größe unbekannt

links-tui-retired = Entfernt

links-tui-error = Fehler

links-tui-reload = Neu laden

links-tui-warning = Warnung

links-tui-ready = Bereit

links-tui-retired-acceptance-original-capture = Entfernte Annahme, ursprüngliche Erfassung

links-tui-policy-prepared = Vorgaben lokal vorbereitet. Strg+G prüft Warteschlange und Geltungsbereich.

links-tui-pending-capture = Warten Sie auf die ausstehende Bestätigung unter Links. Die Erfassung bleibt erhalten.

links-tui-invalid-paste = Eingefügter Text ungültig oder länger als 64 KiB. Die Erfassung bleibt erhalten. Teilen Sie die Liste oder entfernen Sie Steuerzeichen.

links-tui-invalid-input = Ungültige oder zu große Eingabe. Korrigieren Sie das Feld. Der Entwurf bleibt erhalten.

links-tui-no-pending-config = Keine ausstehenden Einträge zu konfigurieren. Angenommene Aufträge behalten ihre Optionen.

links-tui-no-pending-options = Keine ausstehenden Einträge. j öffnet die Optionen des jeweiligen Auftrags.

links-tui-recipe-preview = Strg+G: Vorschau anzeigen und Vorgaben vor dem Erstellen des Stapels annehmen.

links-tui-incomplete-response = Unvollständige Stapelantwort. Behalten Sie den Entwurf und prüfen Sie dieselbe Anfrage vor einem neuen Versuch.

links-tui-batch-removed = Stapel entfernt, Aufträge und Dateien beibehalten.

links-tui-retry-notice = Wiederholen Sie bei Bedarf dieselbe Aktion. Schlüssel und Revision bleiben erhalten.

links-tui-read-cancelled = Lesen abgebrochen, Erfassung beibehalten.

links-tui-technical-error = Das Ziel ließ sich nicht vorbereiten. Prüfen Sie den Pfad. Der Entwurf bleibt erhalten. Möglicherweise gekürztes technisches Detail: { $detail }

links-tui-imported-count = { $files ->
        [one] { $files } Datei geladen. Prüfen Sie den Stapel vor dem Erstellen. Kein Download gestartet.
       *[other] { $files } Dateien geladen. Prüfen Sie den Stapel vor dem Erstellen. Kein Download gestartet.
    }

links-tui-submission-counts = Angenommen: { $accepted } · Gestartet: { $started } · Abgelehnt: { $rejected }

links-tui-field-value = { $label }: { $value }

links-tui-policy-values = { $mode } / { $streams } / { $rate }

links-tui-global-stamp = Globale Vergleichsrevision r{ $revision }

links-tui-queue-stamp = Warteschlange { $id } r{ $revision }

links-tui-identity = { $name }
    { $id }
    r{ $revision }

links-tui-queue-pending = { $name } r{ $revision } | { $pending } ausstehend

links-tui-entry-identity = Stapel { $id } r{ $revision } / Eintrag { $entry }

links-tui-job-id = Auftrag: { $id }

links-tui-retired-record = { $label }: { $id } r{ $revision }

links-tui-queue-policy-snapshot = Warteschlangenstand r{ $revision }: { $policy }

links-tui-queue-creation = Warteschlange beim Erstellen: { $name } r{ $revision }

links-tui-append-capture = [ An Erfassung anhängen ]

links-tui-replace-capture = [ Erfassung ersetzen ]

links-tui-back-without-reading = [ Zurück ohne Lesen ]

links-tui-jobs = Aufträge

links-tui-selection-count = { $selected }/{ $entries }

links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | { $rows } ausgewählt
    { $warnings } Warnungen
    { $description }

links-tui-review-heading = { $name } | r{ $revision } | { $size }

links-tui-row-name = { $entry } { $name }

links-tui-submission-result = { $status }: { $problem }

links-tui-public-diagnostic-message = Öffentliche Diagnosemeldung:

links-tui-public-diagnostic-action = Öffentliche Diagnoseaktion:

links-tui-public-diagnostic-abbreviated = Die öffentliche Diagnose ist bereits gekürzt. Der private Datensatz bleibt erhalten.

links-package-title = Pakete

links-package-none = Kein Paket

links-package-legacy = Paket bei der Annahme nicht erfasst

links-package-create = Paket erstellen

links-package-rename = Paket umbenennen

links-package-assign = Zeilen zuweisen

links-package-remove = Leeres Paket entfernen

links-package-unconfirmed = Änderung unbestätigt. Prüfen Sie Stapel und Pakete, bevor Sie das weitere Vorgehen wählen. Die Änderung wird nicht erneut gesendet.

links-package-scope = { $action } · Stapel { $batch }, Revision { $revision } · Zeilen: { $rows }

links-package-label = { $name } (ID { $id })

links-package-row-accepted = Zeile { $row } · Angenommen: { $label }

links-package-row-pending = Zeile { $row } · Ausstehend: { $label }

links-package-heading = Pakete im Stapel { $batch } · Revision { $revision }

links-package-no-origin = Auftrag { $id }: keine Stapelherkunft erfasst.

links-package-origin = Auftrag { $id } · Angenommen aus Stapel { $batch }, Zeile { $row } · { $label }

links-package-invalid-name = [{ $code }] Geben Sie einen Namen mit 1 bis 128 UTF-8-Byte ohne Steuerzeichen und ohne äußere Leerzeichen ein.

links-package-capacity = [{ $code }] Dieser Stapel hat bereits 16 Pakete. Entfernen Sie ein ungenutztes Paket, bevor Sie ein weiteres erstellen.

links-package-not-found = [{ $code }] Dieses Paket existiert im Stapel nicht. Prüfen Sie die aktuellen Paket-IDs.

links-package-invalid-rows = [{ $code }] Geben Sie 1 bis 128 verschiedene IDs ausstehender Zeilen dieses Stapels an.

links-package-entry-accepted = [{ $code }] Eine angenommene Zeile behält ihr ursprüngliches Paket. Nehmen Sie die Zeile aus der Änderung heraus.

links-package-not-empty = [{ $code }] Verschieben Sie ausstehende Zeilen aus diesem Paket, bevor Sie es entfernen.

links-package-group = { $label } · Ausgewählt: { $selected } · Ausstehend: { $pending } · Angenommen: { $accepted }

links-package-space = { $unknown ->
        [0] Ausgewählte ausstehende Zeilen · Gesamt in Byte: { $bytes } · Unbekannte Größen: 0.
       *[other] Ausgewählte ausstehende Zeilen · Bekannte Teilsumme in Byte: { $bytes } · Unbekannte Größen: { $unknown } · Gesamtsumme unbekannt.
    }

links-package-all-selected = Über alle Pakete ausgewählt: { $count }. Die Gruppierung ändert die Sendereihenfolge nicht.

links-package-tui-open = P Pakete

links-package-tui-keys = Links/Rechts Gruppe · Hoch/Runter Zeile · Leertaste Markieren · N Erstellen · R Umbenennen · A Zuweisen · D Entfernen · F5 Aktualisieren · Esc Zurück

links-package-tui-name-keys = Eingabe Prüfen · Esc Zurück

links-package-tui-confirm-keys = Y Anwenden · Bild auf/ab Blättern · Esc Zurück. Nach einem Konflikt oder einer unbestätigten Änderung aktualisiert F5 die Daten. Eingabe prüft die neue Revision.

links-package-tui-origin = F8 Ursprung

links-package-tui-origin-keys = F5 Aktualisieren · Pfeil hoch/runter Blättern · Esc Zurück

links-package-cli-help = Pakete eines Stapels prüfen oder bearbeiten. Änderungen erfordern die erfasste Stapelrevision.

links-package-cli-list = Pakete und Zeilen genau der angeforderten Stapelrevision anzeigen.

links-package-cli-origin = Gespeicherte Stapelherkunft eines Auftrags prüfen.

links-package-cli-name = Paketname: 1 bis 128 UTF-8-Byte, ohne äußere Leerzeichen.

links-package-cli-rows = Explizite IDs ausstehender Zeilen, durch Kommas oder Leerzeichen getrennt.

links-package-cli-revision = Erfasste Stapelrevision verwenden. Ein Konflikt muss geprüft werden.

links-package-cli-none = Paketzuweisung genau der aufgeführten Zeilen entfernen.

links-package-cli-package = Positive ID eines Pakets dieses Stapels.

links-package-cli-reread = Paket- und Stapelabfrage beziehen sich nicht mehr auf dieselbe Revision. Prüfen Sie den Stapel erneut.

links-package-refresh = Pakete aktualisieren

links-package-back = Zurück

links-package-confirm = Änderung bestätigen

links-package-name = Paketname

links-package-mark-row = Zeile markieren oder Markierung aufheben

links-package-inspect-origin = Stapelherkunft prüfen

links-package-pending = Bestätigung ausstehend…

links-package-review = Paketänderung prüfen

links-package-detail-stale = Der Stapel hat sich geändert. Aktualisieren Sie seine Pakete und prüfen Sie den Entwurf vor dem Anwenden.

links-package-marks = Markierte Zeilen: { $rows }

links-package-prev = Vorherige Gruppe

links-package-next = Nächste Gruppe

links-gui-drop-occupied = Beenden oder schließen Sie den aktuellen Editor oder Vorgang und legen Sie die Links erneut ab. Position und Erfassung bleiben erhalten.

links-gui-drop-line = Der abgelegte Link in Zeile { $line } ist keine gültige HTTP(S)-URL ohne Zugangsdaten oder überschreitet 8192 Byte. Es wurde nichts hinzugefügt.

links-gui-drop-invalid = Legen Sie einen oder mehrere HTTP(S)-Links ohne Zugangsdaten ab. Es wurde nichts hinzugefügt.

links-gui-drop-read-failed = Liquid konnte die abgelegten Daten nicht lesen. Ihr Entwurf bleibt erhalten. Legen Sie die Links erneut ab oder kopieren Sie sie und fügen Sie sie unter Links ein.

links-gui-drop-limit = Die Erfassung würde 128 Links oder 64 KiB überschreiten. Kürzen Sie die Liste und legen Sie sie erneut ab. Es wurde nichts hinzugefügt.

links-gui-drop-controls = Die vorhandene Erfassung enthält Steuerzeichen. Bearbeiten Sie sie vor dem Ablegen von Links. Es wurde nichts hinzugefügt.

links-gui-drop-prepared = Die abgelegten Links wurden an die Erfassung angehängt. Prüfen Sie die Liste, bevor Sie einen Stapel speichern.

links-gui-drop-dismiss = Schließen

clipboard-title = Zwischenablage

clipboard-watch = Kopierte Links beobachten (F9)

clipboard-suspend = Zwischenablageüberwachung aktiv · Stoppen (F9)

clipboard-https = Nur HTTPS

clipboard-review = Kopierten Link zum Entwurf hinzufügen

clipboard-added = Kopierter Link zum Entwurf hinzugefügt. Prüfen Sie ihn vor dem Speichern.

clipboard-unavailable = Die Überwachung ist in dieser Sitzung nicht verfügbar. Fügen Sie Links in den Entwurf ein.

clipboard-starting = Verbindung mit der Zwischenablage wird hergestellt…

clipboard-finish-editor = Beenden Sie die aktuelle Bearbeitung oder den Vorgang und fügen Sie den kopierten Link zum Entwurf hinzu.

clipboard-tui-paste = F8 Einfügen
clipboard-tui-append = F8 Anfügen
clipboard-tui-appended = Text angefügt. Vor dem Speichern prüfen.
clipboard-tui-ssh = Zwischenablage über SSH deaktiviert.
clipboard-tui-reading = Zwischenablage wird gelesen…
clipboard-tui-paste-failed = Einfügen fehlgeschlagen. Text prüfen.
clipboard-tui-start = F9 Kopierte Links beobachten

clipboard-tui-unavailable = Manuell einfügen · F9 Überwachung erneut versuchen

clipboard-tui-starting = Verbindung zur Zwischenablage · F9 Stoppen

clipboard-tui-active = Zwischenablageüberwachung aktiv · F9 Stoppen

clipboard-tui-https = HTTPS, ohne ? oder # · Strg+T Filter

clipboard-tui-http = HTTP/HTTPS, ohne ? oder # · Strg+T Filter

clipboard-tui-review = Strg+Y Kopierten Link zum Entwurf hinzufügen

clipboard-rule = HTTP(S)-Links ohne Zugangsdaten, Abfrage oder Fragment.

clipboard-stopping = Zwischenablageüberwachung wird beendet…

clipboard-failed = Die Zwischenablage lässt sich nicht überwachen. Prüfen Sie die Berechtigungen dieser Sitzung, versuchen Sie es erneut oder fügen Sie Links manuell ein.

clipboard-tui-failed = Zwischenablagefehler · F9 Erneut versuchen oder einfügen

clipboard-tui-permission = Berechtigung prüfen oder einfügen · F9 Erneut versuchen

clipboard-permission = Erlauben Sie Liquid in den Systemeinstellungen den Zugriff auf die Zwischenablage oder fügen Sie Links manuell ein.

links-metalink-invalid = Ein Metalink-4-Dokument benötigt je Datei einen einfachen Dateinamen, einen SHA-256-Wert für die gesamte Datei und eine bis fünf HTTP(S)-URLs. ({ $code })

links-metalink-separate = Importieren Sie jedes XML-Dokument separat in eine leere Erfassung.

links-metalink-reference = Metalink-SHA-256 { $hash } · Ersatz-URLs: { $count }

links-xml-invalid = Verwenden Sie genau ein UTF-8-Metalink-4-Dokument ohne DTD. Grenzen: 64 KiB und 4096 XML-Knoten. ({ $code })
