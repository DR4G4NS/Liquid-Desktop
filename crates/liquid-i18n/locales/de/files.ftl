## Files. Missing translations use the English catalog.

tools-files-list = Dateiübertragungen

tools-files-start = Eine Datei über FTP, FTPS oder SFTP herunterladen

tools-files-status = Auftrag prüfen

tools-files-pause = Pausieren und ausstehende Daten in die Teildatei schreiben

tools-files-resume = Am bestätigten Sicherungspunkt fortsetzen

tools-files-restart = Die Teildatei von vorn herunterladen

tools-files-retire = Datensatz entfernen und Dateien behalten

tools-files-capabilities = Verfügbare Protokolle prüfen

tools-files-username = Benutzername auf dem Server (leer für anonymes FTP)

tools-files-pin = SHA-256-Fingerabdruck des SSH-Hostschlüssels

tools-files-key = Lokaler privater SSH-Schlüssel (optional)

tools-files-ca = Vertrauenswürdige Zertifizierungsstelle für FTPS (optional)

tools-files-tls = FTPS-Modus (implicit oder explicit)

tools-files-max = Maximale Dateigröße in Bytes

tools-files-job = { $id } · { $protocol } · { $state } · { $bytes } bestätigte Bytes

tools-files-queued = In Warteschlange

tools-files-running = Übertragung läuft

tools-files-paused = Angehalten

tools-files-interrupted = Unterbrochen

tools-files-failed = Eingriff erforderlich

tools-files-ready = Veröffentlichung ausstehend

tools-files-completed = Abgeschlossen

tools-files-empty = In diesem Profil gibt es keine Dateiübertragungen.

tools-files-platform-available = Sichere Veröffentlichung verfügbar

tools-files-platform-pending = Die Veröffentlichung muss auf dieser Plattform noch validiert werden

tools-files-verified = SHA-256 mit dem Referenzwert abgeglichen

tools-files-calculated = SHA-256 lokal berechnet

tools-files-retired = Datensatz entfernt

tools-files-partial = Teildatei auf dem Datenträger behalten

tools-files-fix-input = Prüfen Sie Protokoll, absoluten Pfad, TLS-Modus und Berechtigungsangaben.

tools-files-fix-host-pin-required = Geben Sie den SHA-256-Fingerabdruck des Hostschlüssels ein, den Sie vom Administrator des SSH-Servers erhalten haben.

tools-files-fix-login-required = Geben Sie den Benutzernamen und ein autorisiertes Konto oder einen lokalen privaten Schlüssel an.

tools-files-fix-cleartext-credentials = Verwenden Sie außerhalb der Loopback-Verbindung FTPS oder SFTP für die Passwortübertragung.

tools-files-fix-explicit-port = Geben Sie den Port für AUTH TLS in der ftps://-URL an (üblicherweise 21).

tools-files-fix-backend-unavailable = Prüfen Sie die installierte curl-Version und die in der Funktionsübersicht aufgeführten Protokolle.

tools-files-fix-platform = Die Veröffentlichung über Dateihandles muss auf dieser Plattform noch validiert werden.

tools-files-fix-peer-identity = Überprüfen Sie Zertifizierungsstelle, TLS-Hostnamen oder SSH-Hostschlüssel-Fingerabdruck über einen unabhängigen Kanal.

tools-files-fix-tls = Prüfen Sie FTPS-Port, impliziten oder expliziten Modus und Zertifikatskette.

tools-files-fix-authentication = Prüfen Sie vor dem nächsten Versuch Benutzernamen, Konto oder privaten Schlüssel.

tools-files-fix-not-found = Prüfen Sie den Dateipfad auf dem Server und die Berechtigungen des dortigen Benutzers.

tools-files-fix-resume-unsupported = Der Server hat die Fortsetzungsposition abgelehnt. Prüfen Sie die Teildatei und starten Sie von vorn.

tools-files-fix-identity-changed = Die Teildatei oder die Quelle hat sich geändert. Prüfen Sie vor dem Neustart die Prüfsumme.

tools-files-fix-restart-required = Prüfen Sie die Teildatei und starten Sie von vorn, um die vollständige Datei abzurufen.

tools-files-fix-sha256-mismatch = Die empfangene Datei stimmt nicht mit dem SHA-256-Referenzwert überein. Prüfen Sie Quelle und Prüfsumme, bevor Sie neu starten.

tools-files-fix-output-exists = Behalten oder verschieben Sie die vorhandene Datei. Beim Fortsetzen wird die Veröffentlichung erneut versucht, ohne die Nutzdaten noch einmal zu übertragen.

tools-files-fix-publication-ready = Setzen Sie den Auftrag fort, um die bereits auf dem Datenträger vorbereitete Datei zu veröffentlichen.

tools-files-fix-limit = Prüfen Sie das Bytekontingent sowie die Anzahl der Sitzungen und Aufträge in diesem Profil.

tools-files-fix-storage = Prüfen Sie freien Speicherplatz, Berechtigungen und Integrität des Profiljournals.

tools-files-fix-profile-version = Aktualisieren Sie Liquid, um diese Version des Profiljournals zu öffnen.

tools-files-fix-rate-changed = Die Ratenbegrenzung hat sich geändert. Setzen Sie den Auftrag mit der neuen Grenze fort oder starten Sie ihn ohne Referenzprüfsumme von vorn.

tools-files-fix-id-conflict = Verwenden Sie bei geänderten Parametern eine neue Anforderungs-ID.

tools-files-fix-active = Pausieren Sie diese Sitzung, bevor Sie den Auftrag entfernen.

tools-files-fix-job-missing = Prüfen Sie die Liste der Dateiübertragungen dieses Profils.

tools-files-fix-paused = Prüfen Sie den Sicherungspunkt des Auftrags und setzen Sie die Übertragung fort, wenn Sie bereit sind.

tools-files-fix-transport = Prüfen Sie die Verbindung und den Server, bevor Sie am gespeicherten Sicherungspunkt fortsetzen.
