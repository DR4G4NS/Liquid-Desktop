## Queues. Missing translations use the English catalog.

queues-common-conflict = Die Daten haben sich seit der Auswahl geändert. Aktualisieren Sie die Revision oder Vorschau, behalten Sie den Entwurf und bestätigen Sie erneut. ({ $code })

queues-common-unavailable = Die Warteschlange ist nicht mehr verfügbar. Aktualisieren Sie die Liste und wählen Sie eine andere. Aufträge und Dateien bleiben erhalten. ({ $code })

queues-common-protected = Die Warteschlange General lässt sich nicht entfernen. Bearbeiten Sie sie oder legen Sie eine weitere an. ({ $code })

queues-common-in-use = Aufträge oder ausstehende Zeilen verwenden diese Warteschlange. Verschieben Sie sie oder ändern Sie die Warteschlange ausstehender Stapel vor dem Entfernen. Dateien bleiben erhalten. ({ $code })

queues-common-capacity = Die Grenze von 32 aktiven Warteschlangen ist erreicht. Entfernen Sie eine ungenutzte Warteschlange. General bleibt erhalten. ({ $code })

queues-common-history-capacity = Die Grenze von 4096 gespeicherten Warteschlangenanfragen ist erreicht. Verwenden Sie ein anderes Profil. Vorhandene Schlüssel bleiben erhalten. ({ $code })

queues-common-invalid = Prüfen Sie Namen (1 bis 128 Byte), Auftragsgrenze (1 bis 64) und absoluten Verzeichnispfad. ({ $code })

queues-common-directory = Prüfen Sie vor der Annahme das Zielverzeichnis oder dessen Vererbung. ({ $code })

queues-common-intention-conflict = Dieser Schlüssel gehört zu anderen Parametern. Prüfen Sie die vorherige Anfrage oder bereiten Sie ausdrücklich eine neue vor. ({ $code })

queues-common-ambiguous = Die Optionen sind zugleich als Ganzes und feldweise angepasst. Verwenden Sie nur eine der beiden Darstellungen. ({ $code })

queues-common-public-diagnostic = { $guidance }
    Öffentliche Meldung: { $message }
    Wiederherstellungsschritt: { $action }
    { $notice }

queues-common-summary = { $id } r{ $revision } { $name } · { $active }/{ $limit } aktiv · { $waiting } wartend · { $held } zurückgestellt · { $aggregate }

queues-common-heading = { $id } r{ $revision } { $name }

queues-common-admission = Aufnahmepriorität: { $priority } · Höchstens { $limit } aktive Aufträge

queues-common-directory-intent = Verzeichnis für neu angenommene Aufträge: { $directory }

queues-common-profile = Grundlage für Übertragungen: { $profile }

queues-common-global-base = Global

queues-common-inherit = Vererbt. Prüfen Sie die Vorschau der wirksamen Werte.

queues-common-policy-intent = Vorgaben pro Auftrag: { $mode } / { $streams } Datenströme / { $rate }

queues-common-consequences = Priorität und Höchstzahl aktiver Aufträge regeln die Aufnahme. Die vorgegebene Rate gilt je Auftrag. Alle HTTP-Downloads der Warteschlange, auch laufende, teilen sich deren Grenze. Eine Änderung der Grenze lässt die einzelnen Auftragsvorgaben bestehen.

queues-cli-input = { $message } ({ $code })

queues-cli-input-action = Prüfen Sie die Argumente und versuchen Sie es erneut.

queues-cli-invalid-directory = Ungültiges Verzeichnis.

queues-cli-unavailable = Warteschlange nicht verfügbar.

queues-cli-effective = Wirksame Vorgaben für neue Aufträge: { $mode } / { $streams } Datenströme / { $rate }

queues-cli-removed = Warteschlange entfernt, Aufträge und Dateien erhalten: { $id }

queues-cli-help-about = Warteschlangen dieses Profils. Alle Clients verwenden denselben Daemon.

queues-cli-help-list = Warteschlangen und erfasste Auftragszahlen anzeigen.

queues-cli-help-inspect = Konfigurierte und wirksame Optionen anzeigen, ohne sie zu ändern.

queues-cli-help-create = Eine Warteschlange mit wiederholbarer Anfrage erstellen, ohne Aufträge zu starten.

queues-cli-help-edit = Konfiguration unter Angabe einer ausdrücklichen Revision bearbeiten.

queues-cli-help-remove = Eine Warteschlange ohne Aufträge oder ausstehende Zeilen entfernen. Dateien bleiben erhalten.

queues-cli-help-assign = Warteschlange oder Priorität eines angehaltenen Auftrags ändern und sein Ziel behalten.

queues-cli-help-id = Kanonische UUID des angegebenen Auftrags oder der Warteschlange.

queues-cli-help-name = Name der Warteschlange, 1 bis 128 UTF-8-Byte.

queues-cli-help-revision = Erfasste Revision der Warteschlange oder des Auftrags. Bei einem Konflikt bleibt der Entwurf erhalten.

queues-cli-help-queue-revision = Erfasste Revision der Zielwarteschlange.

queues-cli-help-priority = Aufnahmepriorität: low, normal oder high. Sie teilt keine Bandbreite zu.

queues-cli-help-active = Grenze von 1 bis 64 aktiven Aufträgen. Laufende Aufträge werden nicht unterbrochen.

queues-cli-help-directory = Verzeichnis für neu angenommene Aufträge. Bereits angenommene Dateien werden nicht verschoben.

queues-cli-help-profile = UUID des als Grundlage verwendeten Übertragungsprofils.

queues-cli-help-key = UUID dieser Erstellungsanfrage. Behalten Sie beim Wiederholen deren Parameter bei.

queues-cli-help-no-directory = Ausdrücklich kein Verzeichnis verwenden und keines erben.

queues-cli-help-inherit-directory = Wieder das Verzeichnis der Grundkonfiguration erben.

queues-cli-help-global = Profilzuordnung entfernen und die globale Grundkonfiguration verwenden.

queues-cli-help-inherit-policy = Vorgabefelder erben. Eine Zuweisung wendet die Vorgaben erneut an und behält das Ziel bei.

queues-cli-help-mode = Kanonischer Modus auto, sequential oder manual. Die Werte werden unverändert übertragen.

queues-cli-help-streams = Höchstens 1 bis 64 Datenströme je Auftrag. auto misst die nützliche Parallelität.

queues-cli-help-rate = Byte/s pro Auftrag. 0 hebt dessen eigene Grenze auf. Übergeordnete Grenzen gelten weiterhin.

queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept = Warteschlange und Priorität wurden dem Auftrag zugewiesen. Sein Ziel bleibt erhalten.

queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie = Der aktuelle Status wurde geprüft. Die ursprüngliche Anfrage bleibt unbestätigt. Prüfen Sie Warteschlange und Priorität vor dem erneuten Anwenden.

queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin = Verbindung wiederhergestellt, Auswahl beibehalten. Prüfen Sie den aktuellen Auftragsstatus vor dem erneuten Anwenden. Die ursprüngliche Anfrage bleibt unbestätigt.

queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to = Verbindung wiederhergestellt, Entwurf beibehalten. Prüfen Sie die Warteschlange und speichern Sie sie zum Abgleich erneut.

queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before = Die Revision der UUID wurde geprüft. Gewählte Warteschlange und Priorität bleiben erhalten. Prüfen Sie sie vor dem Anwenden.

queues-gui-the-job-changed-after-the-read-or-is-still-active-selection = Der Auftrag hat sich seit dem Lesen geändert oder ist noch aktiv. Die Auswahl bleibt erhalten. Aktualisieren Sie die UUID vor dem Anwenden, sobald der Zustand stabil ist.

queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept = Diese UUID wurde entfernt. Die Auswahl bleibt erhalten. Es gibt keinen ausführbaren Auftrag für die Zuweisung.

queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again = Der Lesevorgang endete ohne bestätigte Antwort. Aktualisieren Sie die UUID erneut. Warteschlange und Priorität bleiben erhalten. Es wurde keine Änderung angewendet.

queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an = Die Vorschau enthält kein Verzeichnis. Wählen Sie ein eigenes Ziel oder konfigurieren Sie ein vererbbares Verzeichnis.

queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft = Die Vorschau passt nicht zur Auswahl. Fordern Sie sie erneut an. Der Entwurf bleibt erhalten.

queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy = Warteschlange gespeichert. Vorhandene Aufträge behalten ihr Ziel und die angewendeten Vorgaben.

queues-gui-queue-removed-no-files-were-deleted = Warteschlange entfernt. Alle Dateien bleiben erhalten.

queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to = Geben Sie einen Namen mit 1 bis 128 Byte, einen absoluten Verzeichnispfad mit höchstens 4096 Byte und eine Grenze von 1 bis 64 aktiven Aufträgen an. Eigene Vorgaben erlauben 1 bis 64 Datenströme und eine ganzzahlige Rate in Byte pro Sekunde.

queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was = Die Warteschlange ist nicht mehr verfügbar. Die Felder bleiben erhalten. Es wurde nichts geändert.

queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri = Revision und Grundlage wurden aktualisiert. Bearbeiteter Name, Priorität, Grenze, Vorgaben und Überschreibungen bleiben erhalten. Beim Speichern werden sie auf die aktuelle Revision angewendet.

queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept = Revision dieser UUID wird gelesen. Warteschlange und Priorität bleiben erhalten.

queues-gui-edit-queue-and-inheritance = Warteschlange und Vererbung bearbeiten

queues-gui-name = Name

queues-gui-active-job-ceiling-1-64 = Höchstzahl aktiver Aufträge (1–64)

queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree = Priorität und Grenze regeln künftige Aufnahmen. Aktive Aufträge laufen weiter. Verzeichnis und Vorgaben wirken bei neuen Aufnahmen oder bei ausdrücklicher erneuter Anwendung.

queues-gui-reusable-transfer-profile = Wiederverwendbares Übertragungsprofil

queues-gui-no-recipe-global-base = Keine eigene Vorgabe, globale Grundlage

queues-gui-save-queue = Warteschlange speichern

queues-gui-back = Zurück

queues-gui-refresh-revision-and-base-keep-fields = Revision und Grundlage aktualisieren und Felder beibehalten

queues-gui-admission-priority = Aufnahmepriorität

queues-gui-queues = Warteschlangen

queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture = Gruppen dieses Daemonprofils. Die globale Grenze gilt weiterhin. Erfasste Einträge behalten ihre angewendeten Optionen auch nach späteren Änderungen der Warteschlange.

queues-gui-waiting-for-daemon-confirmation-draft-kept = Warten auf die Bestätigung des Daemons. Der Entwurf bleibt erhalten.

queues-gui-remove-queue = Warteschlange entfernen

queues-gui-confirm-removal = Entfernung bestätigen

queues-gui-queue-changed-review-it-again-before-removal = Die Warteschlange hat sich geändert. Prüfen Sie sie vor dem Entfernen erneut.

queues-gui-new-queue = Neue Warteschlange

queues-gui-back-to-links = Zurück zu Links

queues-gui-back-to-downloads = Zurück zu Downloads

queues-gui-transfer-profiles = Übertragungsprofile…

queues-gui-no-own-cap-aggregate-ceilings-still-apply = Keine eigene Grenze. Gemeinsame Grenzen gelten weiterhin.

queues-gui-no-default-directory = Kein Standardverzeichnis

queues-gui-edit-queue = Warteschlange bearbeiten

queues-gui-apply-to-job = Auf Auftrag anwenden

queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before = Die Auftragsrevision hat sich geändert oder ist unbestätigt. Aktualisieren Sie die UUID vor dem Anwenden. Die Auswahl bleibt erhalten.

queues-gui-refresh-job-revision-keep-selection = Auftragsrevision aktualisieren und Auswahl behalten

queues-gui-replace-directories-of-all-pending-entries = Verzeichnisse ALLER ausstehenden Einträge ersetzen

queues-gui-keep-every-pending-destination = Alle ausstehenden Ziele behalten

queues-gui-destination-inherit-queue-directory = Ziel: Verzeichnis der Warteschlange erben

queues-gui-destination-custom-path = Ziel: eigener Pfad

queues-gui-review-selection-in-links = Auswahl unter Links prüfen

queues-gui-use-when-adding = Beim Hinzufügen verwenden

queues-gui-general-with-explicit-options = General mit ausdrücklichen Optionen

queues-gui-row = { $name } · { $active } aktiv · { $waiting } wartend · { $held } zurückgestellt

queues-gui-details = { $name } r{ $revision } · Grenze für aktive Aufträge: { $active } · Warteschlangenpriorität: { $priority }

queues-gui-effective-policy = { $origin } · { $mode } · höchstens { $streams } Datenströme

queues-gui-rate = Wirksame Vorgaberate je Auftrag: { $rate }

queues-gui-directory-value = Verzeichnis: { $directory }

queues-gui-remove-confirmation = Warteschlange „{ $name }“ r{ $revision } entfernen. Dies ist nur zulässig, wenn kein Auftrag auf sie verweist. Dateien bleiben erhalten.

queues-gui-assignment-scope = Auf Auftrag „{ $name }“ anwenden. Die gemeinsame Grenze der neuen Warteschlange gilt ab der nächsten Übertragung. Vorgaben, deren Herkunft und Ziel bleiben erhalten.

queues-gui-observation-unavailable = Es liegen keine aktuellen Warteschlangendaten vor. Lokale Änderungen bleiben erhalten. Warten Sie vor dem Anwenden auf eine gültige Antwort des Daemons.

queues-gui-observation-last-known = Letzter bekannter Stand der Warteschlangen und Vorgaben. Lokale Änderungen bleiben erhalten. Warten Sie vor dem Anwenden auf aktuelle Daten des Daemons.

queues-tui-input-too-long-or-contains-controls = Eingabe zu lang oder mit Steuerzeichen

queues-tui-revision-refreshed-visible-fields-are-kept-save = Revision aktualisiert, bearbeitete Felder beibehalten. Prüfen und speichern Sie die Änderungen.

queues-tui-check-name-low-normal-high-priority-jobs1 = Prüfen Sie Namen, Priorität low/normal/high, 1–64 aktive Aufträge, Verzeichnis und Vorgaben inherit/custom mit gültigem Modus, gültiger Stromzahl und Rate.

queues-tui-n-new-e-edit-v-sources-p = n Neu  e Bearbeiten  v Quellen  p Profile
    x Entfernen  Strg+D Standardwerte  d Downloads

queues-tui-tab-fields-save-revision-enter-apply-esc = Tab Felder/Speichern/Revision  Eingabe Anwenden
    Esc Zurück  Strg+U Leeren

queues-tui-x-confirm-removal-esc-enter-back = x Entfernen bestätigen  Esc/Eingabe Zurück

queues-tui-up-down-scroll-esc-back = Pfeil hoch/runter Blättern  Esc Zurück

queues-tui-daemon-supplied-no-field-sources-refresh = Der Daemon lieferte keine Quellen für die Felder. Aktualisieren Sie die Ansicht.

queues-tui-admission-priority-not-bandwidth = Aufnahmepriorität, keine Bandbreitenzuteilung.

queues-tui-waiting = wartend

queues-tui-waiting-for-daemon-queues = Warten auf Warteschlangen des Daemons…

queues-tui-remove-configuration-only-reassign-jobs-first-if = Nur die Konfiguration wird entfernt. Weisen Sie verbleibende Aufträge zuerst neu zu. General bleibt erhalten.

queues-tui-profile-unavailable = Profil nicht verfügbar

queues-tui-selected-profile = Ausgewähltes Profil

queues-tui-arrows-cycle-none-uses-global-defaults = Mit den Pfeiltasten wechseln. none verwendet die globalen Standardwerte.

queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new = Priorität/Grenze: künftige Aufnahmen.
    Verzeichnis/Vorgaben: neue Annahmen.
    Aktive Aufträge laufen weiter. inherit = Vorgaben erben.

queues-tui-waiting-for-confirmation = Bestätigung ausstehend…

queues-tui-queue = Warteschlange

queues-tui-unavailable = nicht verfügbar

queues-tui-priority = Priorität

queues-tui-policy = Richtlinie

queues-tui-inherit-queue-values = Werte der Warteschlange erben

queues-tui-use-form-policy = Vorgaben des Formulars verwenden

queues-tui-keep-applied-policy = Angewendete Vorgaben behalten

queues-tui-directories = Verzeichnisse

queues-tui-replace-all-pending-directories = ALLE ausstehenden Verzeichnisse ersetzen

queues-tui-keep-every-pending-destination = Alle ausstehenden Ziele behalten

queues-tui-destination = Ziel

queues-tui-field-name-in-inherited-directory = Feld = Name im geerbten Verzeichnis

queues-tui-explicit-form-path = Ausdrücklicher Formularpfad

queues-tui-destination-and-file-are-preserved = Ziel und Datei bleiben erhalten

queues-tui-accept-preview = [ Vorschau annehmen ]

queues-tui-apply = [ Anwenden ]

queues-tui-preview = [ Vorschau ]

queues-tui-refresh-revisions-keep-options = [ Revisionen aktualisieren und Optionen behalten ]

queues-tui-explicit-general-no-inheritance = [ General ausdrücklich, ohne Vererbung ]

queues-tui-pending-options-confirm-afterward = Optionen stehen aus. Bestätigen Sie diese anschließend.

queues-tui-local-capture-choosing-queue-does-not-create = Lokale Erfassung. Die Wahl einer Warteschlange erstellt keinen Auftrag.

queues-tui-new-download-choosing-queue-does-not-add = Neuer Download. Die Wahl einer Warteschlange fügt nichts hinzu.

queues-tui-preview-to-see-resolved-values-and-sources = Die Vorschau zeigt aufgelöste Werte und ihre Quellen.

queues-tui-custom = Benutzerdefiniert

queues-tui-every-pending-destination-is-kept = Alle ausstehenden Ziele bleiben erhalten

queues-tui-no-inheritable-directory = Kein vererbbares Verzeichnis

queues-tui-enter-accept-v-sources-per-field = Eingabe Annehmen  v Quellen je Feld

queues-tui-esc-then-o-preview-apply-reset = Esc, dann O: Vorschau Anwenden/Zurücksetzen

queues-tui-arrows-space-changes-tab-selects-action = Pfeile/Leertaste Ändern  Tab Aktion wählen

queues-tui-confirmed = Beleg bestätigt.

queues-tui-observation-required = Kein gültiger aktueller Stand. Behalten Sie den Entwurf und warten Sie vor dem Aktualisieren der Revision auf die Daemonliste.

queues-tui-catalog-current = Aktuelle Liste des Daemons.

queues-tui-catalog-last-known = Zuletzt bekannte Liste. Revisionen bleiben unverändert.

queues-tui-catalog-unavailable = Liste nicht verfügbar. Warten Sie auf den Daemon.

queues-tui-list-row = { $name }  { $active }/{ $limit }  { $waiting } wartend

queues-tui-global = Global

queues-tui-field-name = Name

queues-tui-field-priority = Priorität low/normal/high

queues-tui-field-active = Aktive Aufträge 1..64

queues-tui-field-directory = Verzeichnis: inherit/none/Pfad

queues-tui-field-policy = Vorgaben inherit/custom

queues-tui-field-mode = Modus: inherit/auto/sequential/manual

queues-tui-field-streams = Datenströme: inherit oder 1 bis 64

queues-tui-field-rate = Auftragsrate: inherit oder 0 = keine eigene Grenze

queues-tui-field-profile = Profil none/UUID (Pfeiltasten)

queues-tui-save = [ Speichern ]

queues-tui-refresh-revision = [ Revision aktualisieren und Felder beibehalten ]

queues-tui-refresh-timeout = Zeitüberschreitung beim Aktualisieren des Datensatzes. Behalten Sie die Auswahl und aktualisieren Sie diese UUID erneut.

queues-tui-record-retired = Datensatz entfernt. Behalten Sie die bearbeitete Auswahl und prüfen Sie den Beleg in der Bibliothek. Die Zuweisung ist deaktiviert.

queues-tui-refresh-mismatch = Die Aktualisierung passt nicht zu erfasster UUID oder Revision. Behalten Sie die Auswahl und aktualisieren Sie erneut.

queues-tui-original-unproven = Aktueller Status geprüft. Die ursprüngliche Annahme ist unbestätigt. Prüfen Sie sie vor dem erneuten Anwenden.

queues-tui-preview-mismatch = Die Vorschau hat eine unerwartete Kennung. Aktualisieren Sie den Datensatz und fordern Sie eine neue Vorschau an.

queues-tui-technical-error = Der Vorgang konnte nicht abgeschlossen werden. Behalten Sie die Änderungen und prüfen Sie den Status vor einem weiteren Versuch. Möglicherweise gekürztes technisches Detail: { $detail }

queues-tui-diagnostic-title = Vorgangsdiagnose, Entwurf beibehalten

queues-tui-diagnostic-help = Pfeil hoch/runter Blättern  v/Esc/Eingabe Zurück ohne Anwenden

queues-tui-diagnostic-open = v Vollständige Diagnose lesen und Änderungen behalten

queues-common-aggregate = Gemeinsame Rate der Warteschlange: { $rate }

queues-common-no-queue-cap = Keine Warteschlangengrenze

queues-common-rate-entry-error = Warteschlangengrenze: Geben Sie eine ganze Zahl von 0 bis 1099511627776 B/s ein. 0 hebt die gemeinsame Grenze auf.

queues-common-invalid-rate = Die gemeinsame Warteschlangenrate ist ungültig. Geben Sie 1 bis 1099511627776 B/s ein oder heben Sie die Grenze auf. ({ $code })

queues-common-rate-field = Warteschlangengrenze (B/s, 0 = keine)

queues-common-rate-scope = Alle aktiven HTTP-Downloads dieser Warteschlange teilen sich die Grenze. Andere Grenzen gelten weiterhin.

queues-cli-help-aggregate-rate = Gemeinsame Grenze für HTTP-Nutzdaten dieser Warteschlange in Byte/s. 0 hebt sie auf. Sie gilt für laufende und künftige Übertragungen.
