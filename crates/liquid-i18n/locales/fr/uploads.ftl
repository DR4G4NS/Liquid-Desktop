## Uploads. Missing translations use the English catalog.

tools-uploads-op-destinations = Destinations

tools-uploads-op-add-destination = Configurer une destination

tools-uploads-op-remove-destination = Supprimer une destination

tools-uploads-op-start = Envoyer un fichier local

tools-uploads-op-jobs = Étapes d’envoi

tools-uploads-op-status = Examiner l’envoi

tools-uploads-op-pause = Mettre l’envoi en pause

tools-uploads-op-resume = Reprendre l’envoi

tools-uploads-op-abort = Annuler et supprimer les données temporaires distantes

tools-uploads-op-confirm-remote = Vérifier et accepter le résultat incertain du MOVE

tools-uploads-op-retire = Retirer l’enregistrement et conserver les fichiers

tools-uploads-op-publish-link = Créer une copie partagée temporaire

tools-uploads-op-links = Liens de partage

tools-uploads-op-reveal-link = Révéler le lien donnant accès au fichier

tools-uploads-op-revoke-link = Révoquer le lien et supprimer sa copie

tools-uploads-field-request-id = Identifiant de demande (facultatif)

tools-uploads-field-label = Nom de la destination

tools-uploads-field-backend = Protocole de stockage

tools-uploads-field-base = URL d’un compartiment S3 ou d’une collection WebDAV existants

tools-uploads-field-account = UUID du compte autorisé pour cette origine

tools-uploads-field-username = Nom d’utilisateur WebDAV ou identifiant de clé d’accès S3

tools-uploads-field-region = Région S3 (S3 uniquement)

tools-uploads-field-allow-links = Autoriser les liens S3 révocables

tools-uploads-field-source = Fichier local

tools-uploads-field-key = Clé d’objet relative

tools-uploads-field-sha256 = SHA-256 attendu (facultatif)

tools-uploads-field-id = Identifiant

tools-uploads-field-destination = Identifiant de destination

tools-uploads-field-expires-seconds = Durée de validité en secondes (60 à 86 400)

tools-uploads-no-items = Aucun enregistrement

tools-uploads-total = Octets source

tools-uploads-checkpoint = Octets pouvant servir à la reprise

tools-uploads-verified = SHA-256 distant vérifié par relecture

tools-uploads-original-kept = Fichier local conservé

tools-uploads-state = État

tools-uploads-expiry = Expiration (secondes Unix, UTC)

tools-uploads-copy-url = URL d’accès privée

tools-uploads-upload = Envoi

tools-uploads-queued = En attente

tools-uploads-running = En cours

tools-uploads-paused = En pause

tools-uploads-interrupted = Interrompu

tools-uploads-failed = Échec

tools-uploads-abort-pending = Nettoyage en attente

tools-uploads-cancelled = Annulé

tools-uploads-complete = Terminé

tools-uploads-active = Actif

tools-uploads-revoking = Révocation en cours

tools-uploads-revoked = Révoqué

tools-uploads-preparing = En préparation

tools-uploads-expired = Expiré

tools-uploads-recovery-ambiguous = Examinez la clé distante. Si la réponse au MOVE WebDAV a été perdue, confirmez le résultat en relisant l’objet publié. Si l’identifiant d’un envoi S3 a été perdu, examinez les envois incomplets.

tools-uploads-recovery-auth = Autorisez le compte pour cette origine et vérifiez ses droits de lecture et d’écriture.

tools-uploads-recovery-busy = Examinez l’étape et reprenez-la lorsque les ressources seront disponibles.

tools-uploads-recovery-changed = La source a changé ou la relecture distante donne un autre contenu. Vérifiez les deux copies et le SHA-256 attendu.

tools-uploads-recovery-cleanup = Examinez l’objet temporaire ou la session multipart sur le serveur. Après l’avoir supprimé, demandez de nouveau l’annulation pour vérifier le nettoyage.

tools-uploads-recovery-conflict = Examinez l’objet existant et les étapes associées. Utilisez une autre clé pour conserver les deux fichiers.

tools-uploads-recovery-config = Vérifiez l’adresse du service, le compte, la clé d’objet relative, la région et le SHA-256 de référence.

tools-uploads-recovery-limit = Choisissez une source d’au plus 2 Gio ou retirez des enregistrements terminés avant de continuer.

tools-uploads-recovery-links = Les liens révocables nécessitent un envoi vérifié et une destination S3 privée où leur utilisation a été autorisée, avec les droits de copie, de lecture et de suppression.

tools-uploads-recovery-expiry = Le lien est inactif ou a expiré. Créez un nouveau lien pour accorder de nouveau l’accès.

tools-uploads-recovery-local = Vérifiez que le chemin absolu de la source désigne un fichier ordinaire accessible en lecture.

tools-uploads-recovery-missing = Actualisez les destinations, les étapes d’envoi et les liens du profil.

tools-uploads-recovery-network = Vérifiez le serveur et reprenez la même étape à partir de son dernier reçu conservé durablement.

tools-uploads-recovery-quota = La destination a refusé la taille, le quota ou la fréquence des requêtes. Libérez de l’espace ou patientez, puis reprenez.

tools-uploads-recovery-storage = Conservez le profil et vérifiez l’espace disponible localement, les permissions et la version de la base de données.

tools-uploads-recovery-redirect = Utilisez l’URL finale du service et autorisez cette origine avant de reprendre.
