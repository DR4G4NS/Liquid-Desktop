## Cli. Missing translations use the English catalog.

cli-cmd-profiles = Gérer les profils de transfert des nouvelles tâches.

cli-cmd-profiles-list = Lister les profils de transfert enregistrés.

cli-cmd-profiles-inspect = Afficher les champs et la révision d’un profil de transfert.

cli-cmd-profiles-create = Créer un profil de transfert réutilisable.

cli-cmd-profiles-edit = Modifier les champs choisis du profil. Les tâches déjà acceptées conservent leurs options.

cli-cmd-profiles-remove = Supprimer le profil correspondant à l’UUID et à la révision indiqués.

cli-cmd-transfer-defaults = Consulter et modifier les paramètres de transfert hérités par défaut.

cli-cmd-transfer-defaults-get = Afficher les paramètres de transfert par défaut et leur révision.

cli-cmd-transfer-defaults-set = Mettre à jour les paramètres de transfert par défaut indiqués.

cli-cmd-options = Prévisualiser, appliquer ou réinitialiser les options d’une tâche arrêtée.

cli-cmd-options-preview = Prévisualiser les options effectives et leur origine sans modifier la tâche.

cli-cmd-options-apply = Appliquer les modifications à la révision observée de la tâche.

cli-cmd-options-reset = Réappliquer les champs choisis du profil actuel. Si aucun champ n’est indiqué, la tâche reste inchangée.

cli-cmd-links = Préparer, vérifier et accepter des lots de liens.

cli-cmd-links-create = Enregistrer un lot sans lancer de téléchargement. Lire jusqu’à huit fichiers UTF-8 ou utiliser - pour lire l’entrée standard.

cli-cmd-links-list = Lister les lots enregistrés dans ce profil.

cli-cmd-links-inspect = Examiner les entrées, la sélection, les indices de doublon et les résultats dont les données sensibles sont masquées.

cli-cmd-links-queue = Modifier la file d’attente et les options des lignes en attente. Les lignes déjà acceptées conservent leurs tâches.

cli-cmd-links-edit = Modifier la destination ou fournir une nouvelle URL sans révéler l’ancienne.

cli-cmd-links-select = Sélectionner ou désélectionner des lignes par identifiant. Utiliser --all pour traiter tout le lot examiné.

cli-cmd-links-submit = Accepter les lignes sélectionnées. Utiliser --hold pour les enregistrer ou --start pour lancer les transferts.

cli-cmd-links-remove = Supprimer les métadonnées du lot en conservant ses tâches et ses fichiers.

cli-cmd-replace-source = Remplacer la source et recommencer à zéro en conservant le fichier partiel et l’empreinte SHA-256 de référence.

cli-cmd-renew-source = Reprendre avec un lien renouvelé après avoir vérifié qu’il fournit toujours la même représentation du fichier.

cli-cmd-policy = Modifier certains paramètres de la politique de transfert d’une tâche arrêtée ou en file d’attente.

cli-cmd-mirrors = Remplacer la liste des sources de secours (quatre au maximum). Omettre toutes les URL pour vider la liste.

cli-cmd-limits = Consulter et modifier les limites partagées du profil.

cli-cmd-limits-show = Afficher les limites de ressources et de débit du profil.

cli-cmd-limits-set = Appliquer les limites indiquées en conservant les autres valeurs.

cli-cmd-storage = Consulter ou modifier les quotas de stockage logique par catégorie.

cli-cmd-storage-quotas = Gérer les limites et les réservations de métadonnées du profil.

cli-cmd-storage-quotas-show = Afficher les quotas logiques, les octets utilisés et les réservations.

cli-cmd-storage-quotas-set = Mettre à jour les quotas logiques en octets. Réduire un quota préserve les réservations existantes.

cli-cmd-events = Suivre les changements persistants au format NDJSON et resynchroniser la lecture si le curseur expire.

cli-cmd-daemon-stop = Demander l’arrêt ordonné du démon de ce profil.

cli-cmd-tui = Ouvrir l’interface de terminal pour accéder aux téléchargements, aux liens, aux files d’attente, à la bibliothèque, aux paramètres et aux automatisations.

cli-arg-id = UUID de l’enregistrement à consulter ou à modifier.

cli-arg-batch = UUID du lot examiné.

cli-arg-revision = Révision observée de l’enregistrement. En cas de conflit, relire la révision actuelle.

cli-arg-name = Nom à afficher dans les clients.

cli-arg-directory = Dossier de destination des nouvelles tâches acceptées.

cli-arg-queue = UUID de la file d’attente de destination.

cli-arg-links-create-inherit-directory = Utiliser le dossier de la file d’attente et enregistrer les options héritées lors de la préparation du lot.

cli-arg-links-queue-inherit-directory = Remplacer le dossier de toutes les lignes en attente, y compris celles déjà modifiées, en conservant les noms de fichier.

cli-arg-inputs = Chemins des fichiers de liens en UTF-8, ou - seul pour lire l’entrée standard.

cli-arg-output = Chemin du fichier de destination.

cli-arg-url = URL HTTP ou HTTPS de la ressource.

cli-arg-urls = Jusqu’à quatre URL de sources dont l’équivalence peut être vérifiée.

cli-arg-inherit-name = Utiliser le dossier hérité avec ce nom de fichier.

cli-arg-options-reset-mode = Réappliquer le mode du profil actuel.

cli-arg-options-reset-streams = Réappliquer la limite de flux du profil actuel.

cli-arg-options-reset-rate = Réappliquer le débit du profil actuel.

cli-arg-transfer-defaults-set-no-directory = Effacer le dossier par défaut du profil.

cli-arg-jobs-control-action = Action à examiner ou à appliquer à la sélection.

cli-arg-jobs-list-state = Filtrer les tâches par état.

cli-arg-jobs-list-search = Nom littéral ou UUID à rechercher, dans la limite de 256 octets.

cli-arg-jobs-list-queue = Filtrer par UUID de file d’attente. Omettre ce paramètre pour inclure toutes les files.

cli-arg-jobs-list-limit = Nombre maximal d’enregistrements par page, de 1 à 32.

cli-arg-jobs-list-cursor = Curseur JSON d’une page précédente. Conserver le même filtre, la même recherche, la même file et la même taille de page.

cli-arg-row = Identifiant de la ligne du lot.

cli-arg-links-select-value = Utiliser yes pour sélectionner les lignes ou no pour les désélectionner.

cli-arg-links-select-rows = Identifiants des lignes examinées, séparés par des virgules.

cli-arg-links-select-all = Appliquer la sélection à toutes les lignes examinées.

cli-arg-links-submit-hold = Enregistrer les tâches sélectionnées sans lancer les transferts.

cli-arg-links-submit-start = Lancer les transferts des tâches acceptées.

cli-arg-active-jobs = Nombre maximal de tâches actives pour le profil, de 1 à 64. La valeur initiale est 4.

cli-arg-global-streams = Nombre maximal de flux simultanés dans ce profil.

cli-arg-host-streams = Nombre maximal de flux simultanés par hôte.

cli-arg-volume-writers = Nombre maximal d’écritures simultanées par volume.

cli-arg-global-rate = Plafond global du débit de données utiles en octets/s. Utiliser 0 pour le supprimer.

cli-arg-host-rate = Plafond du débit de données utiles par hôte en octets/s. Utiliser 0 pour le supprimer.

cli-arg-job-json-bytes = Quota en octets pour les tâches sérialisées.

cli-arg-metadata-bytes = Quota en octets pour les métadonnées auxiliaires.

cli-arg-ledger-bytes = Quota en octets pour les registres des plages de données écrites durablement.

cli-arg-event-bytes = Quota en octets pour les événements conservés.

cli-arg-events-after = Numéro de séquence du dernier événement traité.

cli-arg-events-format = Format de sortie des événements (ndjson).

cli-arg-events-once = Effectuer une seule lecture puis quitter.

cli-arg-tui-ascii = Utiliser des caractères et des libellés ASCII.

cli-arg-tui-screen-reader = Redessiner entièrement chaque vue principale lors de la navigation avec un lecteur d’écran.

cli-shell-usage = Utilisation :

cli-shell-commands = Commandes

cli-shell-arguments = Arguments

cli-shell-options = Options

cli-shell-help = Afficher l’aide.

cli-shell-version = Afficher la version.

cli-shell-help-command = Afficher l’aide de la commande indiquée.

cli-shell-default = [par défaut : { $values }]

cli-shell-choices = [valeurs possibles : { $values }]

cli-cmd-browser-plan = Prévisualiser l’enregistrement de l’hôte de messagerie native pour ce profil.

cli-cmd-browser-apply = Enregistrer l’hôte avec l’empreinte exacte obtenue lors de la prévisualisation.

cli-cmd-browser-review-removal = Vérifier l’identité de l’installation qui serait supprimée de ce profil.

cli-cmd-browser-remove = Supprimer l’installation de l’utilisateur correspondant à l’UUID vérifié.

cli-arg-intake = Chemin absolu d’un dossier existant pour les téléchargements du navigateur.

cli-arg-browser-apply-plan = Empreinte SHA-256 renvoyée par browser plan pour ces paramètres.

cli-arg-installation-id = UUID renvoyé par browser review-removal dans ce profil.

cli-input-preview-inherit = Utilisez options apply/reset pour hériter des champs après un aperçu.
cli-input-choose-destination = Choisissez une destination explicite ou un nom hérité.
cli-input-queue-required = Indiquez --queue pour hériter des champs.
cli-input-output-required = Indiquez --output.
cli-input-runtime = Impossible de démarrer le moteur d’exécution du client.
cli-input-destination-file = Indiquez le fichier de destination.
cli-input-current-directory = Impossible de déterminer le répertoire courant.
cli-input-hash = Empreinte SHA-256 incorrecte.
cli-input-resource-unavailable = Ressource indisponible.
cli-input-changed-resource = La ressource HTTP ou l’empreinte SHA-256 attendue a changé. Vérifiez à nouveau la ressource trouvée.
cli-input-changed-preview = L’aperçu a changé. Vérifiez la nouvelle analyse.
cli-input-selection-index = Sélection incorrecte. Utilisez des indices positifs à partir de 1.
cli-input-duplicate-index = Sélection en double. Indiquez chaque indice une seule fois.
cli-input-unknown-index = Indice inconnu. Choisissez un indice de l’aperçu actuel.

cli-parse-unknown-option = Argument inconnu.

cli-parse-unknown-command = Sous-commande inconnue.

cli-parse-command-required = Choisissez une sous-commande.

cli-parse-required = Indiquez les arguments obligatoires.

cli-parse-conflict = Ces arguments ne peuvent pas être utilisés ensemble.

cli-parse-value = Vérifiez la valeur et le nombre d’éléments de cet argument.

cli-parse-suggestion = Vouliez-vous utiliser { $option } ?

cli-parse-help = Utilisez --help avec cette commande pour consulter les options et les valeurs admises.

cli-cmd-appearance = Consulter ou modifier la densité de la liste et la confirmation de fermeture du profil.
cli-arg-appearance-compact = Afficher une liste compacte sur le bureau et dans le terminal.
cli-arg-appearance-confirm-exit = Demander confirmation si des transferts sont en cours.
cli-appearance-conflict = Un autre client a modifié ces réglages. Vérifiez les valeurs avant de réessayer.
cli-appearance-toggle = Tab Choisir   Entrée / Espace Modifier
