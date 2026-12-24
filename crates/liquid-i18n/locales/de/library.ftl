## Library. Missing translations use the English catalog.

library-common-cursor-stale = Die Bibliothek hat sich geändert. Kehren Sie mit derselben Suche zur ersten Seite zurück. ({ $code })

library-common-invalid-query = Prüfen Sie die Anfrage. Zulässig sind bis zu 256 Byte Suchtext und 1 bis 32 Datensätze pro Seite. ({ $code })

library-common-conflict = Der Datensatz hat sich geändert. Prüfen Sie die aktuelle Revision vor der nächsten Bestätigung. ({ $code })

library-common-retired = Der Datensatz wurde entfernt. Die Annahmebestätigung und die Datei bleiben erhalten. ({ $code })

library-common-not-found = Dieser Datensatz existiert nicht. Aktualisieren Sie die Bibliothek und wählen Sie eine andere UUID. ({ $code })

library-common-not-retirable = Dieser Auftrag kann noch ausgeführt oder wiederhergestellt werden. Nur abgeschlossene oder abgebrochene Datensätze ohne aktiven Worker lassen sich entfernen. ({ $code })

library-common-not-in-library = Der Datensatz fällt nicht unter den aktuellen Bibliotheksfilter. Prüfen Sie seinen aktuellen Status. ({ $code })

library-common-invalid-path = Dieser lokale Speicherort wird nicht unterstützt. Prüfen Sie den absoluten Pfad und den Typ. ({ $code })

library-common-missing = Die Datei oder das Verzeichnis ist nicht mehr verfügbar. Stellen Sie den Speicherort wieder her oder prüfen Sie das Ziel. ({ $code })

library-common-access-denied = Der Speicherort ist nicht zugänglich. Prüfen Sie vor der nächsten Aktion die Berechtigungen. ({ $code })

library-common-artifact-unavailable = Der Speicherort ließ sich nicht prüfen. Prüfen Sie die Datei und das zugehörige Verzeichnis. ({ $code })

library-common-artifact-changed = Das Objekt hat sich geändert. Prüfen Sie es vor dem Öffnen. Sein Inhalt wurde nicht geprüft. ({ $code })

library-common-not-published = Die Identität keiner veröffentlichten Datei ist ausreichend belegt. Das Öffnen des Verzeichnisses ist eine eigene Aktion. ({ $code })

library-common-local-busy = Eine lokale Aktion steht aus. Warten Sie auf das Ergebnis, ohne die Aktion zu wiederholen. ({ $code })

library-common-local-unavailable = Der lokale Worker ist nicht verfügbar. Die Öffnungsanfrage wurde möglicherweise bereits gesendet. Wiederholen Sie sie nicht automatisch. ({ $code })

library-common-local-unsupported = Das native Öffnen wurde auf dieser Plattform nicht verifiziert. Nutzen Sie die Prüfung ohne Öffnen oder den Speicherort im Inspektor. ({ $code })

library-common-local-rejected = Das System hat die Aktion abgelehnt. Prüfen Sie vor einem weiteren Versuch den Speicherort. ({ $code })

library-common-local-service-unavailable = Der erforderliche Desktopdienst ist nicht verfügbar. Prüfen Sie das Desktopportal oder den Dateimanager Ihrer Sitzung. ({ $code })

library-common-local-cancelled = Das Desktopportal hat die Anfrage abgebrochen. Wiederholen Sie sie nur, wenn Sie die Datei oder das Verzeichnis öffnen möchten. ({ $code })

library-common-local-outcome-unknown = Die Rückmeldung des Desktops ging verloren. Prüfen Sie vor einer neuen Anfrage, ob sich eine Anwendung geöffnet hat. Liquid wiederholt die Anfrage nicht automatisch. ({ $code })

library-common-public-diagnostic = { $guidance }
    Öffentliche Meldung: { $message }
    Öffentliche Aktion: { $action }
    { $notice }

library-common-completed = Abgeschlossen

library-common-history = Verlauf

library-common-date-not-recorded = Datum nicht erfasst

library-common-date-unavailable = Datum außerhalb des unterstützten Bereichs

library-common-recorded-utc = { $date } UTC

library-common-open-file = Datei öffnen

library-common-reveal-file = Im Dateimanager anzeigen

library-common-open-directory = Verzeichnis öffnen

library-common-probe = Ohne Öffnen prüfen

library-common-dispatch = An das System senden

library-common-validated = Ohne Öffnen einer Anwendung geprüft. Der Inhalt wurde nicht verifiziert.

library-common-submitted = Anfrage an das System gesendet. Das Öffnen wurde nicht bestätigt und der Inhalt nicht verifiziert.

library-common-receipt = Datensatz entfernt: { $id } r{ $previous } → r{ $revision }, Sequenz { $sequence }

library-common-receipt-scope = Vorgangsbeleg ohne ausführbaren Auftrag oder Speicherort. Seine Anzeige startet weder Downloads noch Anwendungen.

library-common-local-result = Lokale Aktion: { $id } r{ $revision } · { $action } · { $mode }

library-cli-page = Bibliothek r{ $revision }: { $first }–{ $last } / { $total }

library-cli-row = { $id } | { $state } | { $name }

library-cli-older = Cursor zu älteren Einträgen: { $cursor }

library-cli-newer = Cursor zu neueren Einträgen: { $cursor }

library-cli-transport = Die Antwort wurde nicht bestätigt. Aktualisieren Sie vor einem weiteren Versuch dieselbe Auswahl. Technische Diagnose: { $detail }

library-cli-local-pending = Das lokale Ergebnis ist unbestätigt. Die Aktion wurde dem System möglicherweise bereits übermittelt. Wiederholen Sie sie nicht automatisch.

library-cli-artifact-target = Erfasster Speicherort: { $id } r{ $revision }: { $path }

library-cli-help-about = Bibliothek und Verlauf durchsuchen und lokale Aktionen ausdrücklich anfordern.

library-cli-help-list = Abgeschlossene Dateien anzeigen. --history schließt abgebrochene, fehlgeschlagene und unterbrochene Aufträge ein.

library-cli-help-inspect = Datensatz oder Entfernungsbeleg anzeigen, ohne Dateien zu öffnen.

library-cli-help-retire = Nur den Datensatz entfernen. Datei und Annahmekennung bleiben erhalten.

library-cli-help-open = Öffnen der veröffentlichten Datei anfordern. --probe prüft sie, ohne sie zu öffnen.

library-cli-help-locate = Anzeige der veröffentlichten Datei im Dateimanager anfordern. --probe prüft sie, ohne sie zu öffnen.

library-cli-help-open-directory = Das Zielverzeichnis unabhängig von der Datei öffnen lassen.

library-cli-help-id = Genaue UUID des Datensatzes.

library-cli-help-revision = Explizit erfasste Revision. Sie wird nicht automatisch ersetzt.

library-cli-help-history = Abgebrochene, fehlgeschlagene und unterbrochene Datensätze einschließen.

library-cli-help-search = Name oder vollständige UUID. Eine entfernte UUID liefert nur den technischen Beleg.

library-cli-help-limit = Seitengröße von 1 bis 32.

library-cli-help-cursor = Von der Bibliothek gelieferter JSON-Cursor für ältere oder neuere Ergebnisse. Suche, Filter und Seitengröße bleiben erhalten.

library-cli-help-probe = Prüfen, ohne Anwendungen zu öffnen oder den Dateiinhalt zu verifizieren.

library-gui-finish-pending = Schließen Sie die laufende Aktion ab oder wählen Sie in der offenen Bestätigung, dass der Datensatz erhalten bleibt, bevor Sie einen anderen Beleg prüfen.

library-gui-reconnected = Verbindung wiederhergestellt. Aktualisieren Sie die Bibliothek vor der nächsten Aktion. Suche, Bestätigung und Position bleiben erhalten.

library-gui-retired = Datensatz entfernt. Fertige Dateien und Teildateien bleiben erhalten. Aktualisieren Sie die Ergebnisse, um fortzufahren.

library-gui-unknown-size = Größe unbekannt

library-gui-record = Bibliotheksdatensatz

library-gui-back-results = Zurück zu den Ergebnissen

library-gui-receipt-limit = Dieser Beleg bewahrt die Vorgangskennung. Er enthält weder einen ausführbaren Auftrag noch einen Dateipfad. Seine Anzeige startet keinen Download.

library-gui-select-record = Wählen Sie einen Datensatz aus.

library-gui-unknown = Unbekannt

library-gui-integrity-history = Die gespeicherten Angaben zu Veröffentlichung und Integrität beschreiben den damaligen Stand. Die aktuelle Prüfung kontrolliert Identität und Größe, ohne den Inhalt erneut zu hashen oder zu verifizieren.

library-gui-open-file = Datei öffnen

library-gui-reveal-file = Im Dateimanager anzeigen

library-gui-probe-file = Identität und Größe prüfen

library-gui-open-directory = Zielordner

library-gui-retire = Datensatz entfernen…

library-gui-confirm-retirement = Entfernen des Datensatzes bestätigen

library-gui-retirement-scope = Fertige Dateien und Teildateien, ursprüngliche Stapelaufträge, Belege und angenommene Schlüssel bleiben erhalten. WAL und frühere Sicherungen werden nicht sicher gelöscht.

library-gui-retire-keep-files = Diesen Datensatz entfernen und Dateien behalten

library-gui-keep-record = Datensatz behalten

library-gui-verification-none = Es wurde keine externe Referenz angegeben. Ein lokaler Fingerabdruck belegt keine Echtheit.

library-gui-verification-pending = Der damalige Vergleich mit der Referenz wurde nicht abgeschlossen.

library-gui-verification-matched = Bei der Veröffentlichung stimmte die Referenz überein. Dies belegt weder den aktuellen Inhalt noch die Echtheit.

library-gui-verification-mismatch = Die Referenz stimmte nicht überein. Die Datei wurde nicht als vollständig und verifiziert veröffentlicht.

library-gui-file-validated-directory = Der Zielordner wurde geprüft. Es wurden weder Dateiinhalte verifiziert noch Öffnungsanfragen an das System gesendet.

library-gui-file-validated = Aktuelle Identität und Größe wurden geprüft. Der Inhalt wurde nicht verifiziert und keine Öffnungsanfrage an das System gesendet.

library-gui-file-submitted = Das System hat die ausdrückliche Anfrage angenommen. Ob eine Anwendung die Datei geöffnet oder angezeigt hat, ist unbestätigt. Der Inhalt wurde nicht verifiziert.

library-gui-workspace = Bibliothek

library-gui-heading = Bibliothek und Verlauf

library-gui-search-label = Suche nach Name oder UUID, bis zu 256 Byte

library-gui-refresh = Aktualisieren

library-gui-search-help = Geben Sie einen Namen oder eine vollständige UUID ein und drücken Sie die Eingabetaste oder wählen Sie Aktualisieren. Eine entfernte UUID zeigt nur ihren Beleg. Jede Seite enthält bis zu 32 Datensätze. Fehlende Datumsangaben bleiben offen.

library-gui-query-draft = Die geänderte Suche wurde noch nicht auf diese Ergebnisse angewendet.

library-gui-catalog-stale = Die Ergebnisse entsprechen dem letzten bekannten Stand oder haben sich geändert. Aktualisieren Sie ab der ersten Seite. Suche und Position bleiben bis zu einer gültigen Antwort erhalten.

library-gui-local-pending = Eine lokale Aktion steht aus. Bis zur Rückmeldung wird keine weitere Öffnungsanfrage gesendet.

library-gui-command-pending = Warten auf die Antwort des Daemons. Anfrage und ausgewählter Datensatz bleiben erhalten.

library-gui-local-slow = Das System benötigt mehr Zeit. Die Aktion steht weiterhin aus. Ein Bereichswechsel bricht sie weder ab noch wiederholt er sie.

library-gui-results = Bibliotheksergebnisse

library-gui-empty = Keine passenden Datensätze. Ändern Sie den Filter oder die Suche und aktualisieren Sie die Ergebnisse.

library-gui-receipt-help = Der technische Beleg enthält weder einen ausführbaren Auftrag noch einen Dateipfad. Ändern Sie die Suche, um einen anderen Datensatz zu prüfen.

library-gui-first = Erste Seite

library-gui-previous = Zurück

library-gui-next = Weiter

library-gui-file-scope = Die lokale Antwort passt nicht zur angeforderten Aktion. Wiederholen Sie das Öffnen nicht automatisch. Prüfen Sie das Ergebnis.

library-gui-page-scope = Die Antwort der Bibliothek passt nicht zu Anfrage und Seite. Aktualisieren Sie die erste Seite. Die bisherigen Ergebnisse bleiben erhalten.

library-gui-retirement-scope-error = Der Beleg passt nicht zum bestätigten Datensatz. Prüfen Sie diese UUID vor einer weiteren Entfernung.

library-gui-artifact-scope = Das zurückgegebene Ziel passt nicht zum gewählten Datensatz. Aktualisieren Sie die Bibliothek vor einer weiteren lokalen Aktion.

library-gui-unavailable = Diese Ergebnisse wurden noch nicht gelesen. Verbinden Sie sich mit dem Daemon und wählen Sie Aktualisieren.

library-gui-page-empty = 0 / { $total } · r{ $revision }

library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }

library-gui-row-title = { $name } · { $state } · { $size }

library-gui-record-identity = { $name } · { $id } r{ $revision }

library-gui-retirement-identity = Datensatz „{ $name }“ entfernen · { $id } r{ $revision }

library-gui-history-order = Reihenfolge im Verlauf: { $order } · { $date }

library-gui-value = { $value }

library-gui-destination = Ziel: { $path }

library-gui-recorded-size = Erfasste Größe: { $size }

library-gui-hash-completion = SHA-256 bei Abschluss: { $hash }

library-gui-hash-reference = Referenz-SHA-256: { $hash }

library-gui-receipt = Datensatz entfernt · { $id } · r{ $previous } → r{ $revision } · Beleg { $sequence }

library-tui-help-pending = Vorgang ausstehend, keine Wiederholung
    Strg+C/q Client beenden, Systemaktion läuft weiter

library-tui-help-search = Eingabe Name oder UUID suchen  Esc Text behalten
    h und Komma werden bei der Eingabe als Text übernommen

library-tui-help-list = / Suchen  t Filter  n Älter  b Neuer
    Eingabe Prüfen  o Öffnen  f Anzeigen  d Ordner  x Entfernen
    r Erste Seite aktualisieren  Esc Zurück  , Einstellungen

library-tui-help-receipt = / Name oder UUID suchen  r Aktualisieren  t Filter
    Pfeil hoch/runter Blättern  Esc Zurück  , Einstellungen
    Vorgangsbeleg, schreibgeschützt

library-tui-help-inspect = Pfeil hoch/runter Blättern  o Öffnen  f Anzeigen  d Ordner
    x Entfernen  r Aktualisieren  Esc Bibliothek  , Einstellungen

library-tui-help-retire = x Entfernen des Datensatzes bestätigen
    Esc/Eingabe Datensatz behalten  Pfeil hoch/runter Blättern

library-tui-help-local = Tab Modus/Senden/Zurück  Leertaste Modus wechseln
    Pfeil hoch/runter Details  Eingabe Wählen  Esc Zurück

library-tui-help-diagnostic = Pfeil hoch/runter Blättern  v/Esc/Eingabe Zurück ohne Anwenden

library-tui-diagnostic-title = Bibliotheksdiagnose, Kontext beibehalten

library-tui-diagnostic-open = v Vollständige Diagnose lesen und Kontext behalten

library-tui-search-label = Name oder UUID suchen

library-tui-query = { $filter } | { $search }

library-tui-draft-search = Suchentwurf: { $search }{ $cursor }

library-tui-page-range = r{ $revision } { $first }–{ $last } / { $total } Datensätze{ $stale }

library-tui-refresh-required = (Aktualisierung erforderlich)

library-tui-no-records = Keine passenden Datensätze. Mit t den Filter ändern.

library-tui-loading = Bibliotheksdatensätze werden geladen…

library-tui-record-retired = Datensatz entfernt

library-tui-receipt-revisions = Revision r{ $previous } → r{ $revision }

library-tui-receipt-sequence = Belegsequenz: { $sequence }

library-tui-receipt-identity = Dieser Beleg bewahrt die Kennung eines angenommenen Vorgangs.

library-tui-receipt-no-location = Er enthält weder einen ausführbaren Auftrag noch einen Dateipfad.

library-tui-receipt-no-effects = Seine Anzeige startet weder Downloads noch Anwendungen.

library-tui-receipt-other-query = Suchen Sie nach einem Namen oder einer vollständigen UUID, um einen anderen Datensatz zu prüfen.

library-tui-bytes = Empfangene Byte: { $received } · Gesamt in Byte: { $total }

library-tui-unknown = unbekannt

library-tui-history-order = Position im Verlauf: { $ordinal } · Datum: { $date }

library-tui-historical-evidence = Veröffentlichung und Hashwerte beziehen sich auf den damaligen Stand.

library-tui-action-identity-check = Aktuelles Vorhandensein und Identität werden auf ausdrückliche Anforderung geprüft.

library-tui-no-content-recheck = Weder das Öffnen noch die Prüfung ohne Öffnen verifiziert den Inhalt erneut.

library-tui-local-hash = Lokaler SHA-256-Wert: { $hash }

library-tui-reference-hash = Referenz-SHA-256: { $hash }

library-tui-unavailable = nicht verfügbar

library-tui-not-supplied = nicht angegeben

library-tui-verification = Damalige Prüfung: { $verification }

library-tui-retire-title = Datensatz aus der Bibliothek entfernen?

library-tui-retire-file-kept = Die heruntergeladene Datei bleibt erhalten.

library-tui-retire-keys-kept = Angenommene Stapelzeilen und Anfragekennungen bleiben erhalten.

library-tui-retire-no-erasure = Dies ist keine sichere Löschung. Frühere Sicherungen und das WAL können den Verlauf weiterhin enthalten.

library-tui-retire-confirm = [ x Diesen Datensatz entfernen ]

library-tui-retire-back = Esc/Eingabe behält den Datensatz bei.

library-tui-local-identity = Bei Dateiaktionen wird die ursprünglich erfasste Identität geprüft.

library-tui-local-unverified = Der aktuelle Inhalt wird nicht verifiziert.

library-tui-local-mode = Modus: { $mode }

library-tui-probe-submit = [ Prüfen, ohne eine Anwendung zu öffnen ]

library-tui-dispatch-submit = [ An das System senden ]

library-tui-local-back = [ Zurück und Datensatz behalten ]

library-tui-probe-result = Ohne Öffnen einer Anwendung geprüft. Der aktuelle Inhalt wurde nicht verifiziert.

library-tui-dispatch-result = An das System gesendet. Das Öffnen ist unbestätigt und der aktuelle Inhalt wurde nicht verifiziert.

library-tui-local-delayed = Die lokale Aktion verzögert sich und wurde möglicherweise bereits gesendet. Warten Sie, ohne sie zu wiederholen.

library-tui-retired-notice = Datensatz entfernt: { $id } r{ $revision }. Datei behalten. Aktualisieren Sie die erste Seite.

library-tui-page-mismatch = Unerwartete Bestätigung der Bibliotheksseite. Aktualisieren Sie die erste Seite.

library-tui-retirement-mismatch = Unerwarteter Entfernungsbeleg. Behalten Sie die Auswahl bei und prüfen Sie sie vor einem weiteren Versuch.

library-tui-target-mismatch = Unerwartetes Dateiziel. Aktualisieren Sie den Bibliotheksdatensatz.

library-tui-local-mismatch = Unerwartetes lokales Ergebnis. Prüfen Sie es vor einer weiteren Aktion.

library-tui-no-published-file = Keine veröffentlichte Datei ist im Verlauf identifiziert. Das Öffnen des Zielordners ist eine separate Aktion (d).

library-tui-search-limit = Die Suche erlaubt bis zu 256 Byte ohne Steuerzeichen.

library-tui-cannot-retire = Nur abgeschlossene oder abgebrochene Datensätze ohne Worker lassen sich entfernen. Brechen Sie wiederherstellbare Aufträge zuerst ab.

library-tui-technical = Der Vorgang konnte nicht abgeschlossen werden. Behalten Sie die Auswahl bei und prüfen Sie sie vor einem weiteren Versuch. Möglicherweise gekürztes technisches Detail: { $detail }

library-cli-cursor-too-long = Der Cursor überschreitet 1024 Byte. Verwenden Sie den von der Bibliothek gelieferten JSON-Cursor.

library-cli-cursor-invalid = Verwenden Sie den von der Bibliothek gelieferten JSON-Cursor und behalten Sie Suche, Filter und Seitengröße bei.

library-common-diagnostic-scroll = Pfeil hoch/runter Blättern | F5 Dieselbe UUID prüfen | Esc Zurück

library-gui-archive-empty = Hier erscheinen abgeschlossene Downloads.

library-gui-history-empty = Dein Verlauf enthält noch keine Downloads.
