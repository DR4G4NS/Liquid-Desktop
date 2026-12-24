## Files. Missing translations use the English catalog.

tools-files-list = Transferts de fichiers

tools-files-start = Télécharger un fichier par FTP, FTPS ou SFTP

tools-files-status = Examiner la tâche

tools-files-pause = Mettre en pause et écrire sur disque les données en attente

tools-files-resume = Reprendre au dernier point de reprise confirmé

tools-files-restart = Recommencer le téléchargement du fichier partiel à zéro

tools-files-retire = Retirer l’enregistrement et conserver les fichiers

tools-files-capabilities = Vérifier les protocoles disponibles

tools-files-username = Nom d’utilisateur sur le serveur (vide pour le FTP anonyme)

tools-files-pin = Empreinte SHA-256 de la clé d’hôte SSH

tools-files-key = Clé privée SSH locale (facultatif)

tools-files-ca = Autorité de certification FTPS de confiance (facultatif)

tools-files-tls = Mode FTPS (implicit ou explicit)

tools-files-max = Taille maximale du fichier en octets

tools-files-job = { $id } · { $protocol } · { $state } · { $bytes } octets confirmés

tools-files-queued = En attente

tools-files-running = Transfert en cours

tools-files-paused = En pause

tools-files-interrupted = Interrompu

tools-files-failed = Intervention nécessaire

tools-files-ready = En attente de publication

tools-files-completed = Terminé

tools-files-empty = Ce profil ne contient aucun transfert de fichier.

tools-files-platform-available = Publication sécurisée disponible

tools-files-platform-pending = Publication en attente de validation sur cette plateforme

tools-files-verified = SHA-256 vérifié par rapport à la référence

tools-files-calculated = SHA-256 calculé localement

tools-files-retired = Enregistrement retiré

tools-files-partial = Fichier partiel conservé sur le disque

tools-files-fix-input = Vérifiez le protocole, le chemin absolu, le mode TLS et les paramètres d’autorisation.

tools-files-fix-host-pin-required = Saisissez l’empreinte SHA-256 de la clé d’hôte fournie par l’administrateur du serveur SSH.

tools-files-fix-login-required = Indiquez le nom d’utilisateur et un compte autorisé ou une clé privée locale.

tools-files-fix-cleartext-credentials = Utilisez FTPS ou SFTP pour transmettre un mot de passe hors de l’interface de bouclage.

tools-files-fix-explicit-port = Indiquez le port AUTH TLS dans l’URL ftps:// (généralement 21).

tools-files-fix-backend-unavailable = Vérifiez la version de curl du système et les protocoles indiqués dans les capacités du composant.

tools-files-fix-platform = La publication fondée sur des descripteurs de fichier reste à valider sur cette plateforme.

tools-files-fix-peer-identity = Vérifiez l’autorité de certification, le nom TLS ou l’empreinte de la clé d’hôte SSH par un autre canal de confiance.

tools-files-fix-tls = Vérifiez le port FTPS, le mode implicite ou explicite et la chaîne de certificats.

tools-files-fix-authentication = Vérifiez le nom d’utilisateur, le compte ou la clé privée avant de réessayer.

tools-files-fix-not-found = Vérifiez le chemin du fichier distant et les permissions de l’utilisateur sur le serveur.

tools-files-fix-resume-unsupported = Le serveur a refusé la position de reprise. Examinez le fichier partiel et recommencez à zéro.

tools-files-fix-identity-changed = Le fichier partiel ou la source a changé. Vérifiez votre somme de contrôle avant de recommencer.

tools-files-fix-restart-required = Examinez le fichier partiel et recommencez à zéro pour récupérer le fichier complet.

tools-files-fix-sha256-mismatch = Le fichier reçu ne correspond pas à l’empreinte SHA-256 de référence. Vérifiez la source et l’empreinte avant de recommencer.

tools-files-fix-output-exists = Conservez ou déplacez le fichier existant. Reprendre relance la publication sans retransférer les données du fichier.

tools-files-fix-publication-ready = Reprenez pour publier le fichier déjà préparé sur le disque.

tools-files-fix-limit = Vérifiez le quota en octets et le nombre de sessions et de tâches dans ce profil.

tools-files-fix-storage = Vérifiez l’espace disponible, les permissions et l’intégrité du journal du profil.

tools-files-fix-profile-version = Mettez Liquid à jour pour ouvrir cette version du journal du profil.

tools-files-fix-rate-changed = Le plafond de débit a changé. Reprenez avec la nouvelle limite, ou recommencez à zéro si la tâche n’a pas de somme de contrôle de référence.

tools-files-fix-id-conflict = Utilisez un nouvel identifiant de demande pour un jeu de paramètres différent.

tools-files-fix-active = Mettez cette session en pause avant de retirer la tâche.

tools-files-fix-job-missing = Consultez la liste des transferts de fichiers du profil.

tools-files-fix-paused = Vérifiez le point de reprise de la tâche, puis reprenez le transfert lorsque vous êtes prêt.

tools-files-fix-transport = Vérifiez la connexion et le serveur avant de reprendre au point de reprise enregistré.
