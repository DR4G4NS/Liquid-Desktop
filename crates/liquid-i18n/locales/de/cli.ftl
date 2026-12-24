## Cli. Missing translations use the English catalog.

cli-cmd-profiles = Übertragungsprofile für neu angenommene Aufträge verwalten.

cli-cmd-profiles-list = Gespeicherte Übertragungsprofile auflisten.

cli-cmd-profiles-inspect = Felder und Revision eines Übertragungsprofils anzeigen.

cli-cmd-profiles-create = Ein wiederverwendbares Übertragungsprofil erstellen.

cli-cmd-profiles-edit = Ausgewählte Profilfelder ändern. Bereits angenommene Aufträge behalten ihre Optionen.

cli-cmd-profiles-remove = Das Profil mit der angegebenen UUID und Revision entfernen.

cli-cmd-transfer-defaults = Vererbte Standardwerte für Übertragungen abrufen und ändern.

cli-cmd-transfer-defaults-get = Aktuelle Standardwerte für Übertragungen und ihre Revision anzeigen.

cli-cmd-transfer-defaults-set = Die angegebenen Standardwerte für Übertragungen aktualisieren.

cli-cmd-options = Optionen eines gestoppten Auftrags vorab anzeigen, anwenden oder zurücksetzen.

cli-cmd-options-preview = Wirksame Optionen und ihre Herkunft anzeigen, ohne den Auftrag zu ändern.

cli-cmd-options-apply = Änderungen auf die eingesehene Revision des Auftrags anwenden.

cli-cmd-options-reset = Ausgewählte Felder aus dem aktuellen Profil erneut übernehmen. Ohne Feldangabe bleibt der Auftrag unverändert.

cli-cmd-links = Linkstapel vorbereiten, prüfen und annehmen.

cli-cmd-links-create = Einen Stapel dauerhaft speichern, ohne einen Download zu starten. Bis zu acht UTF-8-Dateien einlesen oder mit - von der Standardeingabe lesen.

cli-cmd-links-list = Die in diesem Profil gespeicherten Stapel auflisten.

cli-cmd-links-inspect = Einträge, Auswahl, Hinweise auf Duplikate und Ergebnisse mit ausgeblendeten vertraulichen Daten prüfen.

cli-cmd-links-queue = Warteschlange und Optionen ausstehender Zeilen ändern. Bereits angenommene Zeilen behalten ihre Aufträge.

cli-cmd-links-edit = Das Ziel ändern oder eine neue URL angeben, ohne die bisherige URL offenzulegen.

cli-cmd-links-select = Zeilen anhand ihrer ID auswählen oder abwählen. Mit --all den gesamten geprüften Stapel bearbeiten.

cli-cmd-links-submit = Ausgewählte Zeilen annehmen. Mit --hold speichern oder mit --start die Übertragungen starten.

cli-cmd-links-remove = Stapelmetadaten entfernen und die zugehörigen Aufträge und Dateien behalten.

cli-cmd-replace-source = Die Quelle ersetzen und von vorn beginnen. Die Teildatei und der SHA-256-Referenzwert bleiben erhalten.

cli-cmd-renew-source = Mit einem erneuerten Link fortsetzen, sobald bestätigt ist, dass er dieselbe Dateirepräsentation liefert.

cli-cmd-policy = Einzelne Übertragungseinstellungen eines gestoppten oder eingereihten Auftrags ändern.

cli-cmd-mirrors = Die Liste alternativer Quellen ersetzen (höchstens vier). Ohne URL-Angaben wird die Liste geleert.

cli-cmd-limits = Gemeinsame Grenzwerte des Profils abrufen und ändern.

cli-cmd-limits-show = Ressourcen- und Geschwindigkeitsgrenzen des Profils anzeigen.

cli-cmd-limits-set = Angegebene Grenzwerte übernehmen und die übrigen Werte beibehalten.

cli-cmd-storage = Logische Speicherkontingente je Kategorie abrufen oder ändern.

cli-cmd-storage-quotas = Metadatenkontingente und Reservierungen des Profils verwalten.

cli-cmd-storage-quotas-show = Logische Kontingente, belegte Bytes und Reservierungen anzeigen.

cli-cmd-storage-quotas-set = Logische Kontingente in Bytes aktualisieren. Beim Absenken bleiben vorhandene Reservierungen erhalten.

cli-cmd-events = Dauerhaft gespeicherte Änderungen als NDJSON verfolgen und bei Ablauf des Cursors neu synchronisieren.

cli-cmd-daemon-stop = Ein geordnetes Herunterfahren des Daemons für dieses Profil anfordern.

cli-cmd-tui = Die interaktive Terminaloberfläche für Downloads, Links, Warteschlangen, Bibliothek, Einstellungen und Automatisierungen öffnen.

cli-arg-id = UUID des Datensatzes, der geprüft oder geändert werden soll.

cli-arg-batch = UUID des geprüften Stapels.

cli-arg-revision = Eingesehene Revision des Datensatzes. Bei einem Konflikt die aktuelle Revision erneut abrufen.

cli-arg-name = Name zur Anzeige in den Clients.

cli-arg-directory = Zielverzeichnis für neu angenommene Aufträge.

cli-arg-queue = UUID der Zielwarteschlange.

cli-arg-links-create-inherit-directory = Das Verzeichnis der Warteschlange verwenden und beim Vorbereiten des Stapels die vererbten Optionen festhalten.

cli-arg-links-queue-inherit-directory = Das Verzeichnis aller ausstehenden Zeilen ersetzen, auch bei bereits bearbeiteten Zeilen. Die Dateinamen bleiben erhalten.

cli-arg-inputs = Pfade zu UTF-8-Dateien mit Links oder - als einziges Argument für die Standardeingabe.

cli-arg-output = Pfad zur Zieldatei.

cli-arg-url = HTTP- oder HTTPS-URL der Ressource.

cli-arg-urls = Bis zu vier URLs für Quellen, deren Gleichwertigkeit sich überprüfen lässt.

cli-arg-inherit-name = Das geerbte Verzeichnis mit diesem Dateinamen verwenden.

cli-arg-options-reset-mode = Den Modus aus dem aktuellen Profil erneut übernehmen.

cli-arg-options-reset-streams = Die Begrenzung der Datenströme aus dem aktuellen Profil erneut übernehmen.

cli-arg-options-reset-rate = Die Übertragungsrate aus dem aktuellen Profil erneut übernehmen.

cli-arg-transfer-defaults-set-no-directory = Die Angabe des Standardverzeichnisses aus dem Profil entfernen.

cli-arg-jobs-control-action = Aktion, die für die Auswahl geprüft oder angewendet werden soll.

cli-arg-jobs-list-state = Nach Auftragsstatus filtern.

cli-arg-jobs-list-search = Zu suchender Name im Wortlaut oder UUID, höchstens 256 Bytes.

cli-arg-jobs-list-queue = Nach der UUID der Warteschlange filtern. Ohne diese Angabe werden alle Warteschlangen berücksichtigt.

cli-arg-jobs-list-limit = Maximale Anzahl der Datensätze pro Seite, von 1 bis 32.

cli-arg-jobs-list-cursor = JSON-Cursor einer vorherigen Seite. Filter, Suchbegriff, Warteschlange und Seitengröße beibehalten.

cli-arg-row = ID der Zeile im Stapel.

cli-arg-links-select-value = Mit yes Zeilen auswählen oder mit no die Auswahl aufheben.

cli-arg-links-select-rows = IDs der geprüften Zeilen, durch Kommas getrennt.

cli-arg-links-select-all = Die Auswahl auf alle geprüften Zeilen anwenden.

cli-arg-links-submit-hold = Ausgewählte Aufträge speichern, ohne Übertragungen zu starten.

cli-arg-links-submit-start = Übertragungen für angenommene Aufträge starten.

cli-arg-active-jobs = Höchstzahl aktiver Aufträge für dieses Profil, von 1 bis 64. Der Anfangswert ist 4.

cli-arg-global-streams = Höchstzahl gleichzeitiger Datenströme in diesem Profil.

cli-arg-host-streams = Höchstzahl gleichzeitiger Datenströme pro Host.

cli-arg-volume-writers = Höchstzahl gleichzeitiger Schreibvorgänge pro Volume.

cli-arg-global-rate = Gesamtgrenze für die Nutzdatenrate in Bytes/s. Mit 0 aufheben.

cli-arg-host-rate = Grenze für die Nutzdatenrate pro Host in Bytes/s. Mit 0 aufheben.

cli-arg-job-json-bytes = Kontingent für serialisierte Aufträge in Bytes.

cli-arg-metadata-bytes = Kontingent für zusätzliche Metadaten in Bytes.

cli-arg-ledger-bytes = Kontingent in Bytes für die Listen der dauerhaft geschriebenen Datenbereiche.

cli-arg-event-bytes = Kontingent für aufbewahrte Ereignisse in Bytes.

cli-arg-events-after = Sequenznummer des zuletzt verarbeiteten Ereignisses.

cli-arg-events-format = Ausgabeformat für Ereignisse (ndjson).

cli-arg-events-once = Einmal lesen und beenden.

cli-arg-tui-ascii = ASCII-Zeichen und ASCII-Beschriftungen verwenden.

cli-arg-tui-screen-reader = Bei der Navigation mit einem Screenreader jede Hauptansicht vollständig neu zeichnen.

cli-shell-usage = Aufruf:

cli-shell-commands = Befehle

cli-shell-arguments = Argumente

cli-shell-options = Optionen

cli-shell-help = Hilfe anzeigen.

cli-shell-version = Version anzeigen.

cli-shell-help-command = Hilfe zum angegebenen Befehl anzeigen.

cli-shell-default = [Standard: { $values }]

cli-shell-choices = [mögliche Werte: { $values }]

cli-cmd-browser-plan = Die Registrierung des Native-Messaging-Hosts für dieses Profil vorab anzeigen.

cli-cmd-browser-apply = Den Host mit dem exakten Prüfsummenwert aus der Vorschau registrieren.

cli-cmd-browser-review-removal = Die Identität der Installation prüfen, die aus diesem Profil entfernt würde.

cli-cmd-browser-remove = Die Benutzerinstallation entfernen, die der geprüften UUID entspricht.

cli-arg-intake = Absoluter Pfad zu einem vorhandenen Verzeichnis für Browser-Downloads.

cli-arg-browser-apply-plan = SHA-256-Prüfsumme, die browser plan für diese Einstellungen ausgegeben hat.

cli-arg-installation-id = UUID, die browser review-removal für dieses Profil ausgegeben hat.

cli-input-preview-inherit = Verwenden Sie options apply/reset, um Felder mit Vorschau zu übernehmen.
cli-input-choose-destination = Wählen Sie ein ausdrückliches Ziel oder einen geerbten Namen.
cli-input-queue-required = Geben Sie --queue an, um Felder zu übernehmen.
cli-input-output-required = Geben Sie --output an.
cli-input-runtime = Die Laufzeitumgebung des Clients konnte nicht gestartet werden.
cli-input-destination-file = Geben Sie die Zieldatei an.
cli-input-current-directory = Das aktuelle Verzeichnis kann nicht ermittelt werden.
cli-input-hash = Ungültiger SHA-256-Wert.
cli-input-resource-unavailable = Ressource nicht verfügbar.
cli-input-changed-resource = Die HTTP-Ressource oder der erwartete SHA-256-Wert hat sich geändert. Prüfen Sie die ermittelte Ressource erneut.
cli-input-changed-preview = Die Vorschau hat sich geändert. Prüfen Sie das neue Suchergebnis.
cli-input-selection-index = Ungültige Auswahl. Verwenden Sie positive Indizes ab 1.
cli-input-duplicate-index = Doppelte Auswahl. Geben Sie jeden Index nur einmal an.
cli-input-unknown-index = Unbekannter Index. Wählen Sie einen Index aus der aktuellen Vorschau.

cli-parse-unknown-option = Unbekanntes Argument.

cli-parse-unknown-command = Unbekannter Unterbefehl.

cli-parse-command-required = Wählen Sie einen Unterbefehl.

cli-parse-required = Geben Sie die erforderlichen Argumente an.

cli-parse-conflict = Diese Argumente lassen sich nicht kombinieren.

cli-parse-value = Prüfen Sie den Wert und die Anzahl der Einträge für dieses Argument.

cli-parse-suggestion = Meinten Sie { $option }?

cli-parse-help = Mit --help sehen Sie die Optionen und zulässigen Werte dieses Befehls.

cli-cmd-appearance = Listendichte und Rückfrage beim Schließen für das Profil abfragen oder ändern.
cli-arg-appearance-compact = Kompakte Liste auf dem Desktop und im Terminal verwenden.
cli-arg-appearance-confirm-exit = Bei aktiven Übertragungen vor dem Schließen fragen.
cli-appearance-conflict = Ein anderer Client hat diese Einstellungen geändert. Prüfe vor dem Speichern die aktuellen Werte.
cli-appearance-toggle = Tab Auswahl   Enter / Leertaste Ändern
