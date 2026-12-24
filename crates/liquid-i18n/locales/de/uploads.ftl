## Uploads. Missing translations use the English catalog.

tools-uploads-op-destinations = Ziele

tools-uploads-op-add-destination = Ziel einrichten

tools-uploads-op-remove-destination = Ziel entfernen

tools-uploads-op-start = Lokale Datei hochladen

tools-uploads-op-jobs = Upload-Vorgänge

tools-uploads-op-status = Upload prüfen

tools-uploads-op-pause = Upload pausieren

tools-uploads-op-resume = Upload fortsetzen

tools-uploads-op-abort = Abbrechen und temporäre Daten auf dem Server bereinigen

tools-uploads-op-confirm-remote = Unbestätigtes MOVE-Ergebnis prüfen und übernehmen

tools-uploads-op-retire = Datensatz entfernen und Dateien behalten

tools-uploads-op-publish-link = Temporäre Kopie zur Freigabe erstellen

tools-uploads-op-links = Freigabelinks

tools-uploads-op-reveal-link = Link anzeigen, der seinem Inhaber Zugriff gewährt

tools-uploads-op-revoke-link = Link widerrufen und zugehörige Kopie entfernen

tools-uploads-field-request-id = Anforderungs-ID (optional)

tools-uploads-field-label = Zielname

tools-uploads-field-backend = Speicherprotokoll

tools-uploads-field-base = URL eines vorhandenen S3-Buckets oder einer vorhandenen WebDAV-Sammlung

tools-uploads-field-account = UUID des für diesen Ursprung autorisierten Kontos

tools-uploads-field-username = WebDAV-Benutzername oder S3-Zugriffsschlüssel-ID

tools-uploads-field-region = S3-Region (nur S3)

tools-uploads-field-allow-links = Widerrufbare S3-Links zulassen

tools-uploads-field-source = Lokale Datei

tools-uploads-field-key = Relativer Objektschlüssel

tools-uploads-field-sha256 = Erwarteter SHA-256-Wert (optional)

tools-uploads-field-id = Kennung

tools-uploads-field-destination = Ziel-ID

tools-uploads-field-expires-seconds = Gültigkeit in Sekunden (60–86400)

tools-uploads-no-items = Keine Einträge

tools-uploads-total = Bytes der Quelldatei

tools-uploads-checkpoint = Für die Fortsetzung nutzbare Bytes

tools-uploads-verified = SHA-256 des entfernten Objekts durch erneutes Lesen geprüft

tools-uploads-original-kept = Lokale Datei bleibt erhalten

tools-uploads-state = Status

tools-uploads-expiry = Ablaufzeit (Unix-Sekunden, UTC)

tools-uploads-copy-url = Private Zugriffs-URL

tools-uploads-upload = Upload

tools-uploads-queued = In Warteschlange

tools-uploads-running = Läuft

tools-uploads-paused = Angehalten

tools-uploads-interrupted = Unterbrochen

tools-uploads-failed = Fehlgeschlagen

tools-uploads-abort-pending = Bereinigung ausstehend

tools-uploads-cancelled = Abgebrochen

tools-uploads-complete = Abgeschlossen

tools-uploads-active = Aktiv

tools-uploads-revoking = Widerruf läuft

tools-uploads-revoked = Widerrufen

tools-uploads-preparing = In Vorbereitung

tools-uploads-expired = Abgelaufen

tools-uploads-recovery-ambiguous = Prüfen Sie den entfernten Objektschlüssel. Ist die Antwort auf ein WebDAV-MOVE verloren gegangen, lesen Sie das veröffentlichte Objekt zur Bestätigung erneut. Prüfen Sie bei einer verlorenen S3-Upload-ID die unvollständigen Uploads.

tools-uploads-recovery-auth = Autorisieren Sie das Konto für diesen Ursprung und prüfen Sie die Lese- und Schreibberechtigungen.

tools-uploads-recovery-busy = Prüfen Sie den Vorgang und setzen Sie ihn fort, sobald die Ressourcen verfügbar sind.

tools-uploads-recovery-changed = Die Quelle oder das Ergebnis beim erneuten Lesen auf dem Server hat sich geändert. Prüfen Sie beide Kopien und den erwarteten SHA-256-Wert.

tools-uploads-recovery-cleanup = Prüfen Sie das temporäre Objekt oder die Multipart-Sitzung auf dem Server. Entfernen Sie es bzw. sie dort und brechen Sie erneut ab, um die Bereinigung zu prüfen.

tools-uploads-recovery-conflict = Prüfen Sie das vorhandene Objekt und die verknüpften Vorgänge. Wählen Sie einen anderen Schlüssel, um beide Dateien zu behalten.

tools-uploads-recovery-config = Prüfen Sie Endpunkt, Konto, relativen Objektschlüssel, Region und SHA-256-Referenzwert.

tools-uploads-recovery-limit = Wählen Sie eine Quelle mit höchstens 2 GiB oder entfernen Sie abgeschlossene Einträge, bevor Sie fortfahren.

tools-uploads-recovery-links = Für widerrufbare Links sind ein überprüfter Upload und ein dafür freigeschaltetes privates S3-Ziel mit Kopier-, Lese- und Löschberechtigung erforderlich.

tools-uploads-recovery-expiry = Der Link ist inaktiv oder abgelaufen. Erstellen Sie einen neuen Link, um erneut Zugriff zu gewähren.

tools-uploads-recovery-local = Prüfen Sie, ob der absolute Quellpfad auf eine lesbare reguläre Datei verweist.

tools-uploads-recovery-missing = Aktualisieren Sie Ziele, Upload-Vorgänge und Links des Profils.

tools-uploads-recovery-network = Prüfen Sie den Server und setzen Sie denselben Vorgang ab dem letzten dauerhaft gespeicherten Beleg fort.

tools-uploads-recovery-quota = Das Ziel hat die Größe, das Kontingent oder die Anfragerate abgelehnt. Geben Sie Speicherplatz frei oder warten Sie und setzen Sie den Vorgang dann fort.

tools-uploads-recovery-storage = Bewahren Sie das Profil auf und prüfen Sie den freien lokalen Speicherplatz, die Berechtigungen und die Datenbankversion.

tools-uploads-recovery-redirect = Verwenden Sie die endgültige Backend-URL und autorisieren Sie diesen Ursprung, bevor Sie fortsetzen.
