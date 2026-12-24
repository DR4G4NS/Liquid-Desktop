## Configuration. Missing translations use the English catalog.

configuration-common-conflict = Die Konfiguration hat sich geändert. Ihr Entwurf bleibt erhalten. Aktualisieren Sie die Revision und fordern Sie vor dem Anwenden eine neue Vorschau an. Code: { $code }

configuration-common-preview-required = Fordern Sie beim Daemon eine Vorschau für genau diesen Vorgang an und prüfen Sie sie vor dem Anwenden. Code: { $code }

configuration-common-profile-unavailable = Das Profil ist nicht mehr verfügbar. Behalten Sie Ihren Entwurf und prüfen Sie die verfügbaren Profile, bevor Sie ein anderes wählen. Code: { $code }

configuration-common-profile-in-use = Warteschlangen verwenden dieses Profil. Weisen Sie ihnen vor dem Entfernen ein anderes Übertragungsprofil zu. Code: { $code }

configuration-common-profile-capacity = Die Höchstzahl an Profilen oder Verlaufseinträgen ist erreicht. Prüfen Sie die gespeicherten Datensätze, bevor Sie einen neuen Vorgang anfordern. Code: { $code }

configuration-common-invalid-profile = Verwenden Sie einen Namen mit 1 bis 128 Bytes ohne Steuerzeichen und gültige Werte für die einzelnen Felder. Code: { $code }

configuration-common-directory = Geben Sie den absoluten Pfad eines vorhandenen Verzeichnisses an (höchstens 512 Bytes). Ein geerbtes Ziel benötigt ein Verzeichnis in der ausgewählten Vererbungskette. Code: { $code }

configuration-common-no-parent = Globale Standardwerte haben keine übergeordnete Ebene. Geben Sie einen Wert vor. Profile und Warteschlangen können ihn erben. Code: { $code }

configuration-common-job-busy = Pausieren Sie den Auftrag und warten Sie, bis laufende Schreibvorgänge abgeschlossen sind, bevor Sie seine Optionen ändern. Code: { $code }

configuration-common-destination-started = Diese Übertragung hat bereits ein Ziel. Behalten Sie es bei oder legen Sie für eine andere Zieldatei einen neuen Auftrag an. Code: { $code }

configuration-cli-directory = Verzeichnis: { $value } ({ $origin })

configuration-cli-input = { $message } Prüfen Sie die Argumente und versuchen Sie es erneut. Code: { $code }

configuration-cli-invalid-directory = Ungültiges Verzeichnis

configuration-cli-invalid-destination = Ungültiges Ziel

configuration-cli-profile-unavailable = Übertragungsprofil nicht verfügbar

configuration-cli-no-parent = Globale Standardwerte haben keine übergeordnete Ebene

configuration-gui-another-draft-is-kept-and-shown-with-its-name-and = Ein weiterer Entwurf ist mit Name und Kennung vorhanden. Speichern oder verwerfen Sie ihn, bevor Sie „Profile“ öffnen.

configuration-gui-apply-mismatch = Die Antwort passt nicht zu Auftrag und Revision des Änderungsvorgangs. Die Anwendung der Änderungen ist unbestätigt. Behalten Sie den Entwurf und prüfen Sie diese UUID.

configuration-gui-apply-this-preview = Diese Vorschau anwenden

configuration-gui-back = Zurück

configuration-gui-back-keep-edit = Zurück und Änderungen behalten

configuration-gui-check-custom-fields-and-the-absolute-directory-inherit-differs-from = Prüfen Sie die angepassten Felder und den absoluten Verzeichnispfad. „Erben“ übernimmt den übergeordneten Wert. Sie können auch ausdrücklich auf eine eigene Grenze oder ein eigenes Verzeichnis verzichten.

configuration-gui-configuration-saved-options-already-applied-to-jobs-and-batches-are = Konfiguration gespeichert. Bereits angenommene Aufträge und Stapel behalten ihre zugewiesenen Optionen.

configuration-gui-confirm-removal = Entfernung bestätigen

configuration-gui-continue-editing = Weiter bearbeiten

configuration-gui-daemon-preview = Vorschau des Daemons

configuration-gui-discard-local-edit = Lokale Änderungen verwerfen

configuration-gui-draft-changed-request-a-new-preview = Der Entwurf wurde geändert. Fordern Sie eine neue Vorschau an.

configuration-gui-draft-defaults = Globale Übertragungsstandardwerte r{ $revision }

configuration-gui-draft-profile = Übertragungsprofil „{ $name }“ · { $identity }

configuration-gui-edit-profile = Profil bearbeiten

configuration-gui-edit-transfer-profile = Übertragungsprofil bearbeiten

configuration-gui-effective-job-options = Wirksame Auftragsoptionen

configuration-gui-finish-the-current-form-or-go-back-before-opening-another = Schließen Sie das aktuelle Formular ab oder gehen Sie zurück, bevor Sie eine andere Konfiguration öffnen. Die Feldwerte bleiben erhalten.

configuration-gui-global-transfer-defaults = Globale Standardwerte für Übertragungen

configuration-gui-invalid-options = Verwenden Sie ganze Zahlen: 1 bis 64 Datenströme und eine Rate in Bytes/s bis höchstens 1 TiB/s. Ein leeres Ratenfeld oder 0 hebt die eigene Grenze auf. „Erben“ übernimmt die übergeordnete Grenze.

configuration-gui-job-changed-draft-kept-refresh-this-uuid-revision-before-applying = Der Auftrag hat sich geändert. Der Entwurf bleibt erhalten. Aktualisieren Sie vor dem Anwenden die Revision dieser UUID.

configuration-gui-job-identity = { $name } · { $id } r{ $revision }

configuration-gui-keep = Beibehalten

configuration-gui-keep-preserves-value-and-origin-reset-takes-the-current-chain = „Beibehalten“ erhält Wert und Herkunft. „Zurücksetzen“ übernimmt die aktuellen geerbten Werte. „Anpassen“ legt eine Ausnahme fest. Prüfen Sie vor dem Anwenden die Vorschau des Daemons.

configuration-gui-new = neu

configuration-gui-new-profile = Neues Profil

configuration-gui-no-own-cap = Keine eigene Grenze

configuration-gui-options-applied-with-revision-and-provenance-execution-was-not-restart = Optionen mit Revision und Herkunft übernommen. Die Ausführung wurde nicht neu gestartet.

configuration-gui-preview-effective-options = Wirksame Optionen vorab anzeigen

configuration-gui-preview-mismatch = Die Vorschau passt nicht zur gewählten UUID und Revision. Behalten Sie die Felder und fordern Sie eine neue Vorschau an.

configuration-gui-preview-policy = { $mode } · höchstens { $streams } Datenströme · { $rate }

configuration-gui-profile-identity = { $id } r{ $revision }

configuration-gui-profile-is-no-longer-available-fields-are-kept-no-change = Das Profil ist nicht mehr verfügbar. Die Felder bleiben erhalten. Es wurden keine Änderungen angewendet.

configuration-gui-profile-mode = { $mode } · höchstens { $streams } Datenströme

configuration-gui-profile-summary = { $name } r{ $revision } · { $origins }

configuration-gui-profiles = Profile

configuration-gui-proposed-destination = Vorgeschlagenes Ziel: { $destination } · { $origin }

configuration-gui-reading-this-uuid-revision-edited-fields-are-kept = Die Revision dieser UUID wird gelesen. Bearbeitete Felder bleiben erhalten.

configuration-gui-refresh-revision-and-base-keep-fields = Revision und Grundlage aktualisieren und Felder beibehalten

configuration-gui-remove-confirmation = Profil „{ $name }“ r{ $revision } entfernen. Nutzt eine Warteschlange dieses Profil, wird die Entfernung abgelehnt. Dateien und Aufträge bleiben erhalten.

configuration-gui-remove-profile-2 = Profil entfernen…

configuration-gui-reply-mismatch = Die Antwort passt nicht zu diesem Konfigurationsvorgang. Behalten Sie den Entwurf und prüfen Sie vor dem nächsten Versuch die Revision.

configuration-gui-revision-and-base-refreshed-name-keep-inherit-customize-choices-and = Revision und Grundlage aktualisiert. Name, Auswahl unter Beibehalten/Erben/Anpassen und die zugehörigen Werte bleiben erhalten. Prüfen Sie sie vor dem Speichern oder einer neuen Vorschau.

configuration-gui-revision-inspected-keep-inherit-customize-and-values-are-kept-request = Revision geprüft. Auswahl unter Beibehalten/Erben/Anpassen und Werte bleiben erhalten. Fordern Sie vor dem Anwenden eine neue Vorschau an.

configuration-gui-save-configuration = Konfiguration speichern

configuration-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid = Der Lesevorgang endete ohne bestätigte Antwort. Aktualisieren Sie diese UUID erneut. Die Felder bleiben erhalten. Es wurde nichts geändert.

configuration-gui-the-read-was-superseded-by-a-newer-change-fields-are = Eine neuere Änderung hat das Leseergebnis überholt. Die Felder bleiben erhalten. Aktualisieren Sie diese UUID vor dem Anwenden erneut.

configuration-gui-these-are-recipes-within-the-daemon-profile-they-do-not = Diese Vorlagen gehören zum Daemon-Profil. Sie erstellen weder Prozesse noch Konten. Änderungen an Vorlagen oder globalen Standardwerten wirken sich nicht nachträglich auf angenommene Aufträge und Stapel aus.

configuration-gui-this-uuid-was-retired-draft-kept-no-executable-job-can = Diese UUID wurde außer Betrieb genommen. Der Entwurf bleibt erhalten. Es gibt keinen ausführbaren Auftrag, der diese Optionen übernehmen kann.

configuration-gui-transfer-profile-name = Name des Übertragungsprofils

configuration-gui-transfer-profiles = Übertragungsprofile

configuration-gui-use-a-1-128-byte-name-without-controls-and-valid = Verwenden Sie einen Namen mit 1 bis 128 Bytes ohne Steuerzeichen und gültige Feldwerte.

configuration-gui-waiting-for-confirmation-the-form-is-kept = Bestätigung ausstehend. Das Formular bleibt erhalten.

configuration-tui-n-new-e-edit-v-sources-x = n Neu  e Bearbeiten  v Quellen  x Entfernen
    Esc Einstellungen  q Beenden

configuration-tui-tab-save-refresh-discard-enter-choose-esc = Tab Speichern/Aktualisieren/Verwerfen  Eingabe Auswählen
    Esc Beibehalten und zurück zu den Einstellungen

configuration-tui-x-confirm-removal-esc-keep = x Entfernung bestätigen  Esc Beibehalten

configuration-tui-up-down-scroll-esc-back = Pfeil hoch/runter Blättern  Esc Zurück

configuration-tui-n-new-e-edit-v-sources-x-2 = n Neu  e Bearbeiten  v Quellen  x Entfernen
    d Standardwerte  Esc Warteschlangen  q Beenden

configuration-tui-tab-fields-save-revision-enter-apply-inherit = Tab Felder/Speichern/Revision  Eingabe Anwenden
    inherit = übergeordneter Wert · 0 = unbegrenzt · Esc Zurück

configuration-tui-x-confirm-removal-esc-back = x Entfernung bestätigen  Esc Zurück

configuration-tui-transfer-profiles = Übertragungsprofile

configuration-tui-transfer-defaults = Standardwerte für Übertragungen

configuration-tui-transfer-profile = Übertragungsprofil

configuration-tui-save = [ Speichern ]

configuration-tui-refresh-revision-keep-fields = [ Revision aktualisieren und Felder beibehalten ]

configuration-tui-discard-edits-reload-observed = [ Änderungen verwerfen und gelesene Werte neu laden ]

configuration-tui-discard-edit-return-to-list = [ Änderungen verwerfen und zurück zur Liste ]

configuration-tui-a-apply-preview-esc-edit-up-down = a Vorschau anwenden  Esc Bearbeiten
    Pfeil hoch/runter Blättern

configuration-tui-tab-fields-preview-revision-enter-choose-keep = Tab Felder/Vorschau/Revision  Eingabe Auswählen
    keep = angewendeter Wert · inherit = Vorlage · Esc Zurück

configuration-tui-apply-selected-fields-only = Nur ausgewählte Felder anwenden:

configuration-tui-input-invalid = Die Eingabe ist zu lang oder enthält Steuerzeichen. Behalten Sie den Entwurf und korrigieren Sie das Feld.

configuration-tui-fields-invalid = Verwenden Sie inherit oder konkrete Werte: einen Modus, 1 bis 64 Datenströme und eine Rate ab 0. Geben Sie für das Verzeichnis inherit, none oder einen absoluten Pfad an.

configuration-tui-defaults-cannot-inherit = Globale Standardwerte können nicht erben. Geben Sie Modus, Zahl der Datenströme, Rate und Verzeichnis ausdrücklich an.

configuration-tui-profile-invalid = Verwenden Sie einen Namen mit 1 bis 128 Bytes und gültige Feldwerte. Der Entwurf bleibt erhalten.

configuration-tui-preview-identity = Die Vorschau hat eine unerwartete Kennung. Aktualisieren Sie den Datensatz und fordern Sie eine neue Vorschau an.

configuration-tui-refresh-timeout = Die Aktualisierung des Datensatzes hat zu lange gedauert. Behalten Sie die vorgesehenen Änderungen und aktualisieren Sie die UUID erneut.

configuration-tui-retired = Dieser Datensatz wurde ausgemustert. Behalten Sie die vorgesehenen Änderungen und prüfen Sie den Beleg in der Bibliothek. „Anwenden“ ist deaktiviert.

configuration-tui-refresh-identity = Das Ergebnis der Aktualisierung passt nicht zur erfassten UUID und Revision. Behalten Sie die vorgesehenen Änderungen und aktualisieren Sie erneut.

configuration-tui-acceptance-unproven = Der aktuelle Zustand wurde geprüft. Die ursprüngliche Annahme ist unbestätigt. Fordern Sie vor dem Anwenden erneut eine Vorschau an.

configuration-tui-patch-invalid = Verwenden Sie keep, inherit oder einen konkreten Wert. Für das Verzeichnis sind keep, inherit:name oder ein absoluter Pfad zulässig. Korrigieren Sie die Felder.

configuration-tui-inspection-technical = Der Datensatz konnte nicht gelesen werden. Behalten Sie den Entwurf und aktualisieren Sie diese UUID. Technische Details (ggf. gekürzt): { $detail }

configuration-tui-caps-stay = 0 hebt die eigene Auftragsgrenze auf. Globale, Host- und Warteschlangengrenzen gelten weiter.

configuration-tui-job-options-scope = Verzeichnis in Generation 0 ohne vorhandene Dateien änderbar. Grenzen bleiben bestehen.

configuration-tui-default-mode = Modus

configuration-tui-default-streams = Datenströme

configuration-tui-default-rate = Auftragsrate (0 = keine eigene Grenze)

configuration-tui-default-directory = Verzeichnis: none oder Pfad

configuration-tui-profile-name = Name

configuration-tui-profile-mode = Modus: inherit/auto/sequential/manual

configuration-tui-profile-streams = Datenströme: inherit oder 1 bis 64

configuration-tui-profile-rate = Rate: inherit oder Wert ab 0

configuration-tui-profile-directory = Verzeichnis: inherit/none/Pfad

configuration-tui-patch-mode = Modus: keep/inherit/Wert

configuration-tui-patch-streams = Datenströme: keep, inherit oder 1 bis 64

configuration-tui-patch-rate = Rate: keep, inherit oder Wert ab 0

configuration-tui-patch-directory = Verzeichnis: keep, inherit:name oder Pfad

configuration-tui-editor-revision = { $target } r{ $revision }

configuration-tui-record-revision = { $id } r{ $revision }

configuration-tui-policy-summary = { $mode } / { $streams } / { $rate }

configuration-tui-inspected-directory = Verzeichnis: { $directory }

configuration-tui-no-directory = keines

configuration-tui-profile-row = { $name } r{ $revision }

configuration-tui-remove-confirmation = { $name }
    { $id } r{ $revision }
    Nur die Vorlage wird entfernt. Weisen Sie den betroffenen Warteschlangen eine andere zu.

configuration-tui-preview-fields = [ Vorschau für ausgewählte Felder ]

configuration-tui-preview-destination = Ziel: { $destination }

configuration-tui-waiting = Bestätigung ausstehend…

pc-term-status = { $phase } / r{ $revision } / Epoche { $epoch }

pc-term-cohort = Gruppe: { $total } · Ausstehend: { $pending } · Pausiert: { $paused }

pc-term-settled = Fortgesetzt: { $continued } · Übersprungen: { $skipped }

pc-term-intent = Angeforderter Vorgang: { $action } { $id }

pc-term-refreshed = Status aktualisiert.

pc-term-confirmed = Vorgang bestätigt. Prüfen Sie übersprungene Aufträge, bevor Sie sie einzeln fortsetzen.

pc-term-indeterminate = Ergebnis unbestätigt. F5 ruft den genauen Beleg ab, ohne den Vorgang zu wiederholen.

pc-term-await-barrier = Pause wird eingeleitet. Schreibvorgänge und Dateiveröffentlichungen werden noch abgeschlossen.

pc-term-await-receipt = Der Beleg des Daemons steht aus.

pc-term-discarded = Die Nachverfolgung wurde verworfen. Der Vorgang beim Daemon wurde weder wiederholt noch abgebrochen. Prüfen Sie vor einer weiteren Aktion den Status.

pc-term-refresh-first = Prüfen Sie das ausstehende Ergebnis und aktualisieren Sie den Status, bevor Sie das Profil ändern.

pc-term-wait-barrier = Warten Sie vor dem Fortsetzen, bis Schreibvorgänge und Dateiveröffentlichungen abgeschlossen sind.

pc-term-wait-ack = Der Beleg des Daemons steht aus. Der Abschluss der Schreibvorgänge und Veröffentlichungen ist noch nicht bestätigt.

pc-term-title = Liquid | Profilsteuerung

pc-term-unavailable = Status nicht verfügbar. Bitte aktualisieren.

pc-term-schedule-review = Der Zeitplan muss geprüft werden. Neue Starts sind gesperrt. Mit Esc und dann F7 den Zeitplan prüfen oder deaktivieren. Die manuelle Profilsteuerung kann geöffnet bleiben.

pc-term-stale = Zuletzt beobachteter Zustand. Vor der nächsten Aktion aktualisieren.

pc-term-held = Zurückgehaltene Aufträge und Einzelpausen bleiben unverändert.

pc-term-may-skip = Beim Fortsetzen können Aufträge übersprungen werden, die einen Eingriff erfordern.

pc-term-pause = Übertragungen des Profils pausieren

pc-term-continue = Gruppe fortsetzen und neue Starts zulassen

pc-term-refresh = Status aktualisieren und abgleichen

pc-term-discard = Unbestätigte Anforderung verwerfen

pc-term-footer = Tab/Pfeiltasten Aktion wählen  Eingabe Anwenden  F5 Aktualisieren
    Esc Zurück  Bild auf/ab Informationen

pc-term-help = Übertragungen im gesamten Profil pausieren und die wiederherstellbaren Aufträge der Gruppe fortsetzen.

pc-term-help-show = Die Zulassung neuer Starts, ausstehende Schreib- und Veröffentlichungsvorgänge und das Ergebnis der letzten Profilaktion anzeigen.

pc-term-help-pause = Aktive Übertragungen pausieren und neue Starts sperren. Zurückgehaltene Aufträge behalten ihren Zustand.

pc-term-help-continue = Neue Starts zulassen und nur wiederherstellbare Aufträge der pausierten Gruppe fortsetzen.

pc-term-help-request-id = UUID dieser Anforderung. Bewahren Sie bei einem Antwortverlust auch den Wert von --revision auf.

pc-term-help-revision = Eingesehene Revision der Profilsteuerung. Ohne Angabe wird sie einmal abgerufen.

pc-term-unexpected = Unerwartete Antwort der Profilsteuerung. Aktualisieren Sie den Status vor der nächsten Aktion.

pc-term-reconcile = Prüfen Sie profile-control show und behalten Sie diese Argumente bei:

pc-term-unconfirmed = Profilvorgang unbestätigt.

pc-term-keep-paused = Manuell pausiert lassen

pc-term-keep-paused-scope = Die Pause wird zu einer manuellen Pause. Die Übertragungen bleiben auch beim nächsten Zeitfenster des Zeitplans pausiert.

browser-settings-title = Browser-Integration

browser-settings-description = Host-Installation und verknüpftes Profil

browser-gui-keyboard = Tab wechselt zwischen Aktionen · F5 aktualisiert · Esc öffnet wieder die Einstellungen

browser-tui-help = F5 Aktualisieren · Pfeil hoch/runter Blättern · Esc Zurück

browser-cli-help-status = Die lokale Host-Installation prüfen, ohne den Daemon zu starten.

browser-status-loading = Installation wird geprüft…

browser-status-idle = Wählen Sie „Aktualisieren“, um die lokale Installation zu prüfen.

browser-status-refresh = Aktualisieren

browser-phase-unsupported = Die Host-Diagnose ist auf dieser Plattform nicht verfügbar.

browser-phase-absent = Der Liquid-Host ist für diesen Benutzer nicht installiert.

browser-phase-partial = Die Host-Installation ist unvollständig.

browser-phase-installed = Die Installationsdateien des Hosts wurden überprüft.

browser-phase-conflict = Bei der Host-Installation liegen Dateikonflikte vor.

browser-phase-removing = Die Entfernung des Hosts steht noch aus.

browser-role-executable = Ausführbare Host-Datei

browser-role-chromium = Chromium-Manifest

browser-role-firefox = Firefox-Manifest

browser-role-binding = Profilzuordnung

browser-state-missing = fehlt

browser-state-owned = geprüft

browser-state-foreign = gehört nicht zu dieser Installation

browser-state-modified = verändert

browser-artifact-line = { $role } · { $state }

browser-profile-matches = Der Host ist mit dem aktuellen Profil verknüpft.

browser-profile-differs = Der Host ist mit einem anderen Profil verknüpft.

browser-environment-matches = Der Host verwendet das aktuelle Datenverzeichnis.

browser-environment-differs = Der Host verwendet ein anderes Datenverzeichnis.

browser-next-absent = Prüfen Sie die Pfade und Berechtigungen mit liquid-native-install plan.

browser-next-partial = Führen Sie liquid-native-install doctor aus, bevor Sie die Installation anhand ihrer ID reparieren.

browser-next-installed = Öffnen Sie die Erweiterung im verknüpften Browser, um die Verbindung zu testen.

browser-next-conflict = Ermitteln Sie die Datei, die den Konflikt verursacht, mit liquid-native-install doctor.

browser-next-removing = Führen Sie liquid-native-install doctor aus und schließen Sie die Entfernung mit der ursprünglichen Installations-ID ab.

browser-error-busy = Ein Vorgang läuft. Aktualisieren Sie den Status nach Abschluss.

browser-error-profile = Wählen Sie ein gültiges Liquid-Profil.

browser-error-installation = Der Installationseintrag konnte nicht überprüft werden. Rufen Sie liquid-native-install doctor auf.

browser-error-permission = Der Zugriff auf die Installation wurde verweigert. Prüfen Sie Ihre Benutzerberechtigungen.

browser-error-unavailable = Die lokale Diagnose ist nicht verfügbar. Versuchen Sie erneut, den Status zu aktualisieren.

browser-status-last = Letzte erfolgreiche Prüfung

browser-settings-local-group = Lokale Einstellungen

browser-setup-plan = Installation prüfen

browser-setup-apply = Installation bestätigen

browser-setup-review-removal = Entfernung prüfen

browser-setup-remove = Entfernung bestätigen

browser-setup-intake = Zielverzeichnis für Links aus dem Browser

browser-setup-cancel = Verwerfen

browser-setup-unsupported = Für die Registrierung über Liquid wird ein Installationsprogramm für diese Plattform benötigt.

browser-setup-invalid-profile = Wählen Sie ein gültiges Profil, bevor Sie die Registrierung vorbereiten.

browser-setup-invalid-directory = Geben Sie den absoluten Pfad eines vorhandenen Verzeichnisses an.

browser-setup-host-missing = Installieren Sie liquid-native-host im selben Verzeichnis wie die ausführbare Liquid-Datei und prüfen Sie die Installation erneut.

browser-setup-busy = Eine Registrierung läuft. Warten Sie den Abschluss ab und aktualisieren Sie dann den Status.

browser-setup-changed = Prüfen Sie Profil, Dateien und Host-Diagnose. Sehen Sie sich vor der Bestätigung eine neue Vorschau an.

browser-setup-unavailable = Die Registrierung für diesen Benutzer war nicht möglich. Prüfen Sie die Berechtigungen und aktualisieren Sie den Status.

browser-setup-receive = Das Profil { $profile } empfängt Links im Verzeichnis { $path }.

browser-setup-targets = Dateien, die Liquid für diesen Benutzer registriert

browser-setup-path = { $path }

browser-setup-review-apply = Bestätigen Sie die Registrierung des Hosts und seiner beiden Manifeste an den angegebenen Pfaden.

browser-setup-plan-id = Prüfsumme des Plans: { $id }

browser-setup-review-remove = Bestätigen Sie die Entfernung der vier verwalteten Dateien für die Installation { $id }. Aufträge und Downloads bleiben erhalten.

browser-setup-installed = Der Host ist registriert. Öffnen Sie die Erweiterung im Browser, um die Verbindung zu prüfen.

browser-setup-removed = Die Host-Registrierung wurde für diesen Benutzer entfernt.
