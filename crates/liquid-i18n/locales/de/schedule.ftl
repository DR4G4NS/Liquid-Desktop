## Schedule. Missing translations use the English catalog.

schedule-enabled = Aktiviert

schedule-disabled = Deaktiviert

schedule-not-set = Nicht konfiguriert

schedule-yes = Ja

schedule-no = Nein

schedule-day-mon = Montag

schedule-day-tue = Dienstag

schedule-day-wed = Mittwoch

schedule-day-thu = Donnerstag

schedule-day-fri = Freitag

schedule-day-sat = Samstag

schedule-day-sun = Sonntag

schedule-result-idle = Keine ausstehende Aktion

schedule-result-saved = Ohne Aktivierung gespeichert

schedule-result-disabled = Deaktiviert

schedule-result-removed = Entfernt

schedule-result-paused = Automatisches Pausieren abgeschlossen

schedule-result-continued = Automatisches Fortsetzen abgeschlossen

schedule-result-skipped-manual = Manuelle Pause beibehalten

schedule-result-waiting-barrier = Warten auf ausstehende Schreibvorgänge

schedule-result-deferred-quota = Fortsetzung wartet auf Kontingent

schedule-result-manual-override = Manuelle Steuerung bis zum nächsten Übergang

schedule-result-clock-behind = Die Uhr liegt vor dem Zeitpunkt des letzten bestätigten Übergangs

schedule-result-needs-review = Prüfung vor der Aufnahme neuer Downloads erforderlich

schedule-month-jan = Januar

schedule-month-feb = Februar

schedule-month-mar = März

schedule-month-apr = April

schedule-month-may = Mai

schedule-month-jun = Juni

schedule-month-jul = Juli

schedule-month-aug = August

schedule-month-sep = September

schedule-month-oct = Oktober

schedule-month-nov = November

schedule-month-dec = Dezember

schedule-date = { $day }. { $month } { $year }, { $clock }

schedule-date-utc = { $date } UTC

schedule-date-transition = { $local } ({ $offset }, UTC { $utc })

schedule-date-unavailable = Datum nicht verfügbar

schedule-problem-conflict = Ein anderer Client hat diesen Zeitplan geändert. Aktualisieren Sie seinen Status und übernehmen Sie ausdrücklich seine Revision, bevor Sie die Anfrage erneut senden. Code: { $code }.

schedule-problem-stale = Diese Vorschau ist nicht mehr aktuell. Aktualisieren Sie sie und prüfen Sie vor dem Aktivieren ihre Auswirkungen. Code: { $code }.

schedule-problem-indeterminate = Das Ergebnis konnte nicht bestätigt werden. Behalten Sie die Anfragekennung und prüfen Sie den Status, bevor Sie den Vorgang wiederholen. Code: { $code }.

schedule-problem-owner-limit = Diese Pause betrifft mehr Aufträge, als sie steuern kann. Reduzieren Sie die Zahl aktiver Aufträge und prüfen Sie erneut. Code: { $code }.

schedule-problem-not-configured = Es ist kein Zeitplan gespeichert. Speichern Sie zuerst ein deaktiviertes Zeitfenster und prüfen Sie die Vorschau vor dem Aktivieren. Code: { $code }.

schedule-problem-quota = Das verfügbare Metadatenkontingent reicht nicht aus. Prüfen Sie die Ressourcen oder entfernen Sie entbehrliche Datensätze und aktualisieren Sie den Status. Code: { $code }.

schedule-problem-origin = Diese Kennung gehört zur automatischen Steuerung. Verwenden Sie für eine neue manuelle Aktion eine neue Kennung. Code: { $code }.

schedule-problem-input = Ungültiger Zeitplan. Prüfen Sie Tage, unterschiedliche Anfangs- und Endzeiten sowie die IANA-Zone. Behalten Sie Ihren Entwurf. Code: { $code }.

schedule-problem-calendar = Ein Zeitfenster ließ sich im unterstützten Kalender nicht berechnen. Prüfen Sie Datum und Zeitzone und fordern Sie eine neue Vorschau an. Code: { $code }.

schedule-problem-invalid-view = Der empfangene Status ist ungültig. Die letzte gültige Ansicht bleibt erhalten. Aktualisieren Sie sie vor einer Aktion. Code: { $code }.

schedule-problem-zone = Diese IANA-Zone fehlt in den festgelegten Zeitzonendaten des Daemons. Prüfen Sie den genauen Namen und fordern Sie eine neue Vorschau an. Code: { $code }.

schedule-problem-technical = Technischer Fehler ohne eigene Übersetzung ({ $code }). Prüfen Sie die Vorgangsdiagnose und aktualisieren Sie den Status vor einer Wiederholung.

schedule-gui-activation-requirements = Speichern Sie diese Konfiguration zunächst deaktiviert. Zum Aktivieren sind dieselbe Konfiguration, eine aktuelle Vorschau und die erfassten Revisionen von Zeitplan und Profil erforderlich.

schedule-gui-back = Zurück zum Zeitplan

schedule-gui-disable = Zeitplan deaktivieren

schedule-gui-disabled-description = Zeitplan gespeichert und deaktiviert.

schedule-gui-discard-tracking = Lokale Nachverfolgung verwerfen

schedule-gui-draft-only = Es ist kein Zeitplan gespeichert. Die Felder bilden einen lokalen Entwurf.

schedule-gui-edge-close = Zeitfenster schließen

schedule-gui-edge-open = Zeitfenster öffnen

schedule-gui-editor-policy = Ein wöchentliches Zeitfenster pro Profil. Bei fehlender Ortszeit das ganze Fenster überspringen, bei doppelter Ortszeit das frühere Auftreten wählen. Nach dem Aufwachen nur den letzten Übergang abgleichen.

schedule-gui-enable = Zeitplan aktivieren

schedule-gui-enabled-description = Zeitplan im Daemon aktiviert.

schedule-gui-end-label = Ende · HH:MM

schedule-gui-field-days-error = Wählen Sie mindestens einen Starttag.

schedule-gui-field-end-error = Ende: HH:MM eingeben, abweichend vom Beginn. Eine frühere Uhrzeit bezeichnet das Ende am Folgetag.

schedule-gui-field-start-error = Beginn: HH:MM zwischen 00:00 und 23:59 eingeben.

schedule-gui-field-zone-error = Zeitzone: ASCII-IANA-Namen mit höchstens 64 Byte eingeben, etwa America/Mexico_City.

schedule-gui-last-known = Zuletzt bekannter Stand. Aktualisieren Sie die Daemondaten vor der nächsten Aktion.

schedule-gui-notice-confirmed = Vorgangsbeleg bestätigt. Prüfen Sie das Zeitplanergebnis. Die Pause kann noch auf Schreibvorgänge warten.

schedule-gui-notice-discarded = Lokale Nachverfolgung verworfen. Der Daemonvorgang wurde weder abgebrochen noch wiederholt.

schedule-gui-notice-refreshed = Status und Revision aktualisiert. Der Entwurf bleibt erhalten.

schedule-gui-operation-scope = Speichern deaktiviert den Zeitplan. Deaktivieren oder Entfernen setzt das Profil nicht fort. Zurückgestellte Aufträge und Einzelpausen bleiben erhalten. Der Daemon läuft nach dem Schließen des Clients weiter. Er weckt den Rechner nicht und arbeitet nicht, wenn er angehalten ist.

schedule-gui-overnight = Endet am Tag nach dem gewählten Starttag.

schedule-gui-owns-pause = Dieser Zeitplan hat die Pause ausgelöst. Er kann nur die von ihm pausierten, wiederaufnehmbaren Aufträge fortsetzen.

schedule-gui-preview-action = Vorschau ohne Auswirkung

schedule-gui-preview-closed-effect = Eine sofortige Aktivierung sperrt neue Starts und fordert bei offenem Profil die Pause der Übertragungen an. Manuelle Pausen bleiben erhalten. Schreibvorgänge und Veröffentlichungen müssen abgeschlossen werden.

schedule-gui-preview-expired = Die Vorschau ist abgelaufen oder der Status hat sich geändert. Aktualisieren Sie sie vor dem Aktivieren.

schedule-gui-preview-open-effect = Eine sofortige Aktivierung kann nur eine von diesem Zeitplan ausgelöste Pause aufheben. Eine manuelle Pause bleibt bestehen.

schedule-gui-preview-pending = Die Vorschau erscheint, sobald der Daemon seinen Kalender liefert. Das Anzeigen aktiviert den Zeitplan nicht.

schedule-gui-preview-title = Zeitplanvorschau

schedule-gui-refresh-preview = Vorschau aktualisieren

schedule-gui-refresh-state = Status und Revision aktualisieren · F5

schedule-gui-remove = Zeitplan entfernen

schedule-gui-save = Deaktiviert speichern

schedule-gui-stale-revision = Ein anderer Client hat diesen Zeitplan geändert. Aktualisieren Sie seine Revision. Bearbeitete Felder bleiben erhalten.

schedule-gui-start-days = Starttage

schedule-gui-start-label = Beginn · HH:MM

schedule-gui-title = Wöchentlicher Profilzeitplan

schedule-gui-unknown-help = Lesen Sie den Beleg derselben Anfrage. Das Verwerfen der Nachverfolgung hebt die Wirkung im Daemon weder auf noch wiederholt es sie.

schedule-gui-unobserved = Zeitplan noch nicht abgerufen.

schedule-gui-waiting-response = Antwort ausstehend. Der Entwurf bleibt erhalten.

schedule-gui-zone-label = IANA-Zone · ausdrücklich angeben

schedule-gui-field-aria = { $label }, Beispiel: { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = Möglicherweise gekürztes technisches Detail: { $details }

schedule-gui-manual-until = Manuelle Steuerung bis { $until }

schedule-gui-last-transition = Letzter erfasster Übergang: { $time }

schedule-gui-preview-meta = IANA { $version } · UTC und Versatz ausdrücklich angegeben · Berechnet: { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day }: ausgewählt

schedule-gui-day-unselected = { $day }: nicht ausgewählt

schedule-gui-omitted = { $count ->
        [0] Im Zeitraum wurde kein Fenster wegen einer fehlenden Ortszeit übersprungen.
        [one] Im Zeitraum wurde ein Fenster wegen einer fehlenden Ortszeit übersprungen.
       *[other] Im Zeitraum wurden { $count } Fenster wegen einer fehlenden Ortszeit übersprungen.
    }

schedule-gui-phase-awaiting-ack = Bestätigung ausstehend

schedule-gui-phase-awaiting-barrier = Warten auf dauerhafte Speicherung

schedule-gui-phase-settled = Bestätigter Status

schedule-gui-phase-rejected = Anfrage abgelehnt

schedule-gui-phase-indeterminate = Ergebnis unbestätigt. Prüfen Sie den aktuellen Status.

schedule-gui-phase-reconciled = Status erfasst. Die ursprüngliche Annahme ist nicht belegt.

schedule-gui-error-preview-changed = Zeitplan oder Profil hat sich geändert. Aktualisieren Sie Status und Vorschau. Der Entwurf bleibt erhalten.

schedule-gui-error-read-timed-out = Die Lesezeit ist abgelaufen. Fordern Sie ausdrücklich eine Aktualisierung an. Der Entwurf bleibt erhalten.

schedule-tui-refreshed-conflict = Änderungen beibehalten. Vergleichen Sie die Revisionen und wählen Sie vor einer neuen Anfrage Aktuelle Revision verwenden. Fordern Sie erneut eine Vorschau an.

schedule-tui-refreshed = Status aktualisiert, lokale Änderungen beibehalten.

schedule-tui-read-expired = Die Lesezeit ist abgelaufen. F5 liest erneut. Entwurf und ausstehende Anfrage bleiben erhalten.

schedule-tui-preview-unconfirmed = Vorschau unbestätigt. Behalten Sie die Änderungen und fordern Sie sie erneut an.

schedule-tui-preview-mismatch = Die Eingaben haben sich geändert oder die Antwort passt nicht zur Anfrage. Fordern Sie eine neue Vorschau an.

schedule-tui-conflict-guidance = F5 behält die Änderungen. Vergleichen Sie die Revisionen und wählen Sie vor dem erneuten Speichern Aktuelle Revision verwenden.

schedule-tui-receipt-confirmed = Beleg bestätigt. Speichern, Deaktivieren und Entfernen setzen das Profil nicht fort.

schedule-tui-preview-blocked = Aktualisieren und klären Sie den ausstehenden Vorgang vor einer weiteren Vorschau.

schedule-tui-complete-editor = Speichern Sie ein deaktiviertes Zeitfenster oder vervollständigen Sie zuerst die Eingabe.

schedule-tui-profile-observation-required = Ein gültiger Stand der Profilsteuerung ist erforderlich.

schedule-tui-requesting-preview = Vorschau beim Daemon angefordert. Es wird nichts gespeichert oder aktiviert.

schedule-tui-mutation-blocked = Aktualisieren oder prüfen Sie den ausstehenden Beleg. Die Anfrage wird nicht wiederholt.

schedule-tui-enable-stale = Nur das gespeicherte Zeitfenster lässt sich mit aktueller Vorschau und unveränderter Profilrevision aktivieren. Fordern Sie eine neue Vorschau an.

schedule-tui-paste-invalid = Fügen Sie eine einzelne Zeile innerhalb der Feldgrenze ein.

schedule-tui-discard-prefix = Lokale Anfrage verworfen:

schedule-tui-discard-effect = Die Wirkung im Daemon wurde weder wiederholt noch aufgehoben.

schedule-tui-rebased = Grundlage aktualisiert, Felder beibehalten. Prüfen Sie sie vor dem Speichern.

schedule-tui-field-limit = Feldgrenze erreicht. Die Eingabe wurde nicht abgeschnitten.

schedule-tui-action-edit = Wöchentliches Zeitfenster bearbeiten

schedule-tui-action-preview-saved = Gespeichertes Zeitfenster als Vorschau anzeigen

schedule-tui-action-disable = Deaktivieren, ohne fortzusetzen

schedule-tui-action-review-enable = Aktivierung prüfen

schedule-tui-action-remove = Konfiguration entfernen

schedule-tui-action-refresh = Status/Beleg aktualisieren

schedule-tui-action-back = Zurück

schedule-tui-action-create = Lokalen Entwurf erstellen oder fortsetzen

schedule-tui-action-enable = Aktuelles Zeitfenster aktivieren

schedule-tui-action-preview-back = Zurück und Änderungen behalten

schedule-tui-action-preview-refresh = Vorschau aktualisieren

schedule-tui-action-remove-confirm = Entfernen und Profilstatus behalten

schedule-tui-action-remove-keep = Konfiguration behalten

schedule-tui-action-discard-tracking = Lokale Anfrage verwerfen

schedule-tui-request-preview = Fordern Sie eine Vorschau an.

schedule-tui-remove-explanation = Das Entfernen des Zeitplans öffnet die Aufnahme nicht und ändert weder Aufträge noch Dateien.

schedule-tui-unavailable = Zeitplan nicht verfügbar. F5 liest den Status.

schedule-tui-stale = Letzter bekannter Stand. Aktualisieren Sie vor einer Änderung.

schedule-tui-reading = Status/Beleg wird gelesen…

schedule-tui-preview-computing = Der Daemon berechnet die Vorschau…

schedule-tui-cannot-enable = Aktivierung nicht möglich. Speichern Sie das Zeitfenster oder aktualisieren Sie Vorschau und Vergleichsrevision (CAS).

schedule-tui-help-days = Links/Rechts Tag  Leertaste Umschalten  Tab Feld
    Esc Behalten  F5 Status

schedule-tui-help-edit = Tab Feld/Aktion  Eingabe Wählen
    Esc Behalten  F5 Status  Strg+U Leeren

schedule-tui-help-actions = Tab Aktion  Eingabe Wählen  Esc Zurück
    F5 Status  Bild auf/ab Informationen

schedule-tui-editing = In Bearbeitung

schedule-tui-current = aktuell

schedule-tui-policies = Speichern deaktiviert ohne Fortsetzung. Fehlende Uhrzeit: Fenster überspringen. Doppelte Uhrzeit: früheres Auftreten. Nach Ausfall: letzter Übergang.

schedule-cli-overnight = Endet am Folgetag

schedule-cli-empty = Legen Sie ein wöchentliches Zeitfenster für dieses Profil an.

schedule-cli-admission-blocked = Der Zeitplan sperrt die Aufnahme. Prüfen oder deaktivieren Sie ihn. Die manuelle Profilsteuerung kann die Aufnahme weiterhin erlauben.

schedule-cli-preview-readonly = Vorschau ohne Aktivierung oder Speicherung.

schedule-cli-preview-current-open = Jetzt kann nur eine vom Zeitplan selbst ausgelöste Pause aufgehoben werden.

schedule-cli-preview-current-close = Jetzt würde eine Profilpause unter Einhaltung der Schreibbarrieren angefordert.

schedule-cli-preview-policies = Zeitlücke: Fenster überspringen | Doppelte Zeit: früheres Auftreten | Verpasst: letzten Übergang abgleichen

schedule-cli-unknown-guidance = Prüfen Sie vor einer Wiederholung schedule get. Behalten Sie Nonce, Revision und Parameter unverändert bei.

schedule-tui-day-mon = Mo

schedule-tui-day-tue = Di

schedule-tui-day-wed = Mi

schedule-tui-day-thu = Do

schedule-tui-day-fri = Fr

schedule-tui-day-sat = Sa

schedule-tui-day-sun = So

schedule-tui-days-required = Mindestens einen Tag wählen

schedule-tui-distinct-times = Beginn und Ende müssen sich unterscheiden

schedule-tui-read-first = Zeitplan mit F5 lesen

schedule-tui-technical-error = Möglicherweise gekürztes technisches Detail: { $detail }

schedule-tui-discarded = Lokale Anfrage verworfen: { $request }. Die Wirkung im Daemon wurde weder wiederholt noch aufgehoben.

schedule-tui-edit-revisions = Bearbeitet r{ $revision } | aktuell r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = Tage

schedule-tui-field-start = Starten

schedule-tui-field-end = Ende

schedule-tui-field-zone = IANA-Zone

schedule-tui-field-preview = Vorschau

schedule-tui-field-save = Deaktiviert speichern

schedule-tui-field-use-revision = Aktuelle Revision verwenden

schedule-tui-field-discard-edit = Änderungen verwerfen und gespeicherten Stand laden

schedule-tui-field-back = Zurück und Änderungen behalten

schedule-tui-phase-awaiting-ack = Beleg ausstehend

schedule-tui-phase-awaiting-barrier = Warten auf Schreibbarrieren

schedule-tui-phase-indeterminate = Ergebnis unbestätigt

schedule-tui-phase-settled = Bestätigt

schedule-tui-phase-rejected = Abgelehnt

schedule-tui-phase-reconciled = Status geprüft

schedule-cli-state-header = Zeitplan r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = Letztes Ergebnis: { $result }

schedule-cli-state-override = Manuelle Steuerung bis: { $time }

schedule-cli-state-transition = Letzter Übergang: { $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = Beleg: { $request } / { $digest }

schedule-cli-preview-computed = Berechnet: { $time } | tzdb { $version }

schedule-cli-preview-open = Zulassen | { $time }

schedule-cli-preview-close = Pausieren | { $time }

schedule-cli-preview-omitted = Übersprungene Zeitfenster: { $count }

schedule-cli-preview-stamp = Vorschaukennung: { $stamp }

schedule-cli-error-days = ISO-Wochentage durch Kommas trennen: mon,tue,wed,thu,fri,sat,sun

schedule-cli-error-repeat-day = Wochentag doppelt angegeben

schedule-cli-error-empty-days = Mindestens einen Tag wählen

schedule-cli-error-stamp = Die Vorschaukennung muss aus 64 kleingeschriebenen Hexadezimalziffern bestehen

schedule-cli-transport-error = Keine bestätigte Antwort des Zeitplandaemons. Technisches Detail: { $detail }

schedule-cli-unknown-detail = Unbestätigtes Ergebnis: { $detail }

schedule-cli-unknown-intent = Diese Anfrage aufbewahren: { $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = Wöchentlicher Profilzeitplan mit ausdrücklicher Vorschau und Aktivierung.

schedule-cli-help-policies = Speichern deaktiviert. Deaktivieren oder Entfernen setzt das Profil nicht fort. Gap=SkipWindow, Fold=Earlier, Misfire=ReconcileLatest.

schedule-cli-help-get = Konfiguration, manuelle Übersteuerung und letztes Ergebnis ohne Ausführung von Aktionen lesen.

schedule-cli-help-preview = Vorschau von bis zu vier Übergängen anzeigen, ohne zu speichern oder zu aktivieren.

schedule-cli-help-save = Immer deaktiviert speichern und die Profilpause beibehalten.

schedule-cli-help-enable = Mit Daemonvorschau und Profilrevisionsprüfung (CAS) aktivieren. Zurückgestellte Aufträge werden nicht gestartet und fehlgeschlagene nicht erneut versucht.

schedule-cli-help-disable = Zukünftige Auswirkungen deaktivieren, ohne eine Profilpause aufzuheben.

schedule-cli-help-remove = Konfiguration entfernen und Aufträge, Dateien sowie aktuelle Pause behalten.

schedule-cli-help-days = Starttage: mon,tue,wed,thu,fri,sat,sun. Montag entspricht Bit 0.

schedule-cli-help-start = Lokale Anfangszeit HH:MM im 24-Stunden-Format.

schedule-cli-help-end = Abweichende Endzeit HH:MM. Eine frühere Uhrzeit liegt am Folgetag.

schedule-cli-help-zone = Genauer IANA-Zonenname, etwa America/Mexico_City. Der Daemon prüft die Regeln.

schedule-cli-help-request = Anfrage-UUID. Behalten Sie beim Abgleich die ursprüngliche Revision und die Parameter bei.

schedule-cli-help-revision = Erfasste Zeitplanrevision. Ohne Angabe einmal lesen.

schedule-cli-help-profile-revision = Revision der Profilsteuerung, die an die ursprüngliche Vorschaukennung gebunden ist.

schedule-cli-help-preview-stamp = Genaue Vorschaukennung. Ohne diese Optionen den Status lesen und eine neue Vorschau anfordern.

schedule-cli-help-limit = Anzahl der Übergänge von 1 bis 4.

schedule-cli-help-json = Versionierte JSON-Ausgabe ohne Fortschrittsmeldungen auf stdout.

schedule-cli-help-no-color = Farben deaktivieren. NO_COLOR wird ebenfalls berücksichtigt.

schedule-cli-help-lang = Sprache der angezeigten Meldungen.

schedule-cli-help-profile = Lokales Profil des gemeinsamen Daemons.

pc-phase-running = Aufnahme offen

pc-phase-pausing = Pause wird vorbereitet, Schreibbarrieren ausstehend

pc-phase-paused = Profil pausiert

pc-action-pause = Profil pausieren

pc-action-continue = Profil fortsetzen

pc-conflict = Das Profil hat sich geändert. Aktualisieren Sie den Status vor einer weiteren Anfrage. Code: { $code }.

pc-barriers = Warten Sie auf den Abschluss ausstehender Schreibvorgänge und aktualisieren Sie dann das Profil. Code: { $code }.

pc-indeterminate = Lesen Sie vor einer weiteren Aktion den Beleg derselben Anfrage. Code: { $code }.

pc-invalid = Der Profilstatus ist ungültig. Aktualisieren Sie den letzten Messstand. Code: { $code }.
