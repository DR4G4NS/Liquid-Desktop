## Library. Missing translations use the English catalog.

library-common-cursor-stale = La bibliothèque a changé. Revenez à la première page en conservant la recherche. ({ $code })

library-common-invalid-query = Vérifiez la requête. La recherche accepte 256 octets et chaque page contient de 1 à 32 enregistrements. ({ $code })

library-common-conflict = L’enregistrement a changé. Vérifiez sa révision actuelle avant de confirmer une autre action. ({ $code })

library-common-retired = L’enregistrement a été retiré. La trace de son acceptation et son fichier sont conservés. ({ $code })

library-common-not-found = Cet enregistrement est introuvable. Actualisez la bibliothèque et choisissez un autre UUID. ({ $code })

library-common-not-retirable = Cette tâche peut encore être exécutée ou récupérée. Seuls les enregistrements terminés ou annulés sans processus de travail peuvent être retirés. ({ $code })

library-common-not-in-library = L’enregistrement ne correspond pas au filtre de la bibliothèque. Vérifiez son état actuel. ({ $code })

library-common-invalid-path = Cet emplacement local n’est pas pris en charge. Vérifiez son chemin absolu et son type. ({ $code })

library-common-missing = Le fichier ou le dossier n’est plus disponible. Rétablissez son emplacement ou examinez la destination. ({ $code })

library-common-access-denied = L’emplacement est inaccessible. Vérifiez les permissions avant de demander une autre action. ({ $code })

library-common-artifact-unavailable = Impossible de vérifier l’emplacement. Examinez le fichier et son dossier. ({ $code })

library-common-artifact-changed = L’objet a changé. Examinez-le avant de l’ouvrir. Son contenu n’a pas été vérifié. ({ $code })

library-common-not-published = Aucun fichier publié n’a pu être identifié avec assez de certitude. L’ouverture du dossier est une action distincte. ({ $code })

library-common-local-busy = Une action locale est en cours. Attendez son résultat sans la répéter. ({ $code })

library-common-local-unavailable = Le processus local est indisponible. La demande d’ouverture a peut-être été envoyée. Évitez toute répétition automatique. ({ $code })

library-common-local-unsupported = L’ouverture native n’a pas été vérifiée sur cette plateforme. Utilisez la vérification sans ouverture ou consultez l’emplacement dans l’inspecteur. ({ $code })

library-common-local-rejected = Le système a refusé l’action. Vérifiez l’emplacement avant de renouveler la demande. ({ $code })

library-common-local-service-unavailable = Le service de bureau nécessaire est indisponible. Vérifiez le portail de bureau ou le gestionnaire de fichiers de votre session. ({ $code })

library-common-local-cancelled = Le portail de bureau a annulé la demande. Renouvelez-la uniquement si vous souhaitez ouvrir le fichier ou le dossier. ({ $code })

library-common-local-outcome-unknown = La confirmation du bureau a été perdue. Vérifiez si une application s’est ouverte avant de renouveler la demande. Liquid ne la répète pas automatiquement. ({ $code })

library-common-public-diagnostic = { $guidance }
    Message public : { $message }
    Action publique : { $action }
    { $notice }

library-common-completed = Terminé

library-common-history = Historique

library-common-date-not-recorded = Date non enregistrée

library-common-date-unavailable = Date hors de la plage prise en charge

library-common-recorded-utc = { $date } UTC

library-common-open-file = Ouvrir le fichier

library-common-reveal-file = Afficher dans le gestionnaire de fichiers

library-common-open-directory = Ouvrir le dossier

library-common-probe = Vérifier sans ouvrir

library-common-dispatch = Transmettre au système

library-common-validated = Vérification effectuée sans ouvrir d’application. Le contenu n’a pas été vérifié.

library-common-submitted = Demande transmise au système. L’ouverture n’est pas confirmée et le contenu n’a pas été vérifié.

library-common-receipt = Enregistrement retiré : { $id } r{ $previous } → r{ $revision }, séquence { $sequence }

library-common-receipt-scope = Reçu de l’opération sans tâche exécutable ni emplacement. Sa consultation ne lance aucun téléchargement et n’ouvre aucune application.

library-common-local-result = Action locale : { $id } r{ $revision } · { $action } · { $mode }

library-cli-page = Bibliothèque r{ $revision } : { $first }–{ $last } / { $total }

library-cli-row = { $id } | { $state } | { $name }

library-cli-older = Curseur vers les plus anciens : { $cursor }

library-cli-newer = Curseur vers les plus récents : { $cursor }

library-cli-transport = Réponse non confirmée. Actualisez la même sélection avant de réessayer. Diagnostic technique : { $detail }

library-cli-local-pending = Résultat local non confirmé. L’action a peut-être déjà été transmise au système. Évitez toute répétition automatique.

library-cli-artifact-target = Emplacement observé : { $id } r{ $revision } : { $path }

library-cli-help-about = Consulter la bibliothèque et l’historique, et demander des actions locales explicites.

library-cli-help-list = Fichiers terminés. Avec --history, inclure les tâches annulées, en échec ou interrompues.

library-cli-help-inspect = Examiner l’enregistrement ou son reçu de retrait sans ouvrir les fichiers.

library-cli-help-retire = Retirer uniquement l’enregistrement et conserver le fichier et l’identifiant d’acceptation.

library-cli-help-open = Demander l’ouverture du fichier publié. Avec --probe, vérifier sans ouvrir.

library-cli-help-locate = Demander l’affichage du fichier publié dans son dossier. Avec --probe, vérifier sans ouvrir.

library-cli-help-open-directory = Demander l’ouverture du dossier de destination indépendamment de celle du fichier.

library-cli-help-id = UUID exact de l’enregistrement.

library-cli-help-revision = Révision explicitement observée. Aucun remplacement automatique.

library-cli-help-history = Inclure les enregistrements annulés, en échec ou interrompus.

library-cli-help-search = Nom ou UUID complet. Si l’UUID a été retiré, seul son reçu technique est renvoyé.

library-cli-help-limit = Taille de page de 1 à 32.

library-cli-help-cursor = Curseur JSON vers les résultats plus anciens ou récents fourni par la bibliothèque. Il conserve la recherche, le filtre et la taille de page.

library-cli-help-probe = Vérifier sans ouvrir d’application ni contrôler le contenu du fichier.

library-gui-finish-pending = Terminez l’action en cours ou choisissez de conserver l’enregistrement dans la confirmation ouverte avant de consulter un autre reçu.

library-gui-reconnected = Connexion rétablie. Actualisez la bibliothèque avant toute autre action. La recherche, la confirmation et la position sont conservées.

library-gui-retired = Enregistrement retiré. Les fichiers définitifs et partiels ont été conservés. Actualisez les résultats pour continuer.

library-gui-unknown-size = Taille inconnue

library-gui-record = Enregistrement de bibliothèque

library-gui-back-results = Retour aux résultats

library-gui-receipt-limit = Ce reçu conserve l’identifiant de l’opération. Il ne contient ni tâche exécutable ni emplacement de fichier et sa consultation ne lance aucun téléchargement.

library-gui-select-record = Sélectionnez un enregistrement.

library-gui-unknown = Inconnu

library-gui-integrity-history = La publication et le contrôle d’intégrité enregistrés décrivent l’état passé. La vérification du fichier actuel contrôle son identité et sa taille sans recalculer ni vérifier son contenu.

library-gui-open-file = Ouvrir le fichier

library-gui-reveal-file = Afficher dans le gestionnaire de fichiers

library-gui-probe-file = Vérifier l’identité et la taille

library-gui-open-directory = Dossier de destination

library-gui-retire = Retirer l’enregistrement…

library-gui-confirm-retirement = Confirmer le retrait de l’enregistrement

library-gui-retirement-scope = Les fichiers définitifs et partiels, les intentions de lot d’origine, les reçus et les clés acceptées sont conservés. Le WAL et les sauvegardes antérieures ne sont pas effacés de façon sécurisée.

library-gui-retire-keep-files = Retirer cet enregistrement et conserver les fichiers

library-gui-keep-record = Conserver l’enregistrement

library-gui-verification-none = Aucune référence externe n’a été fournie. Une empreinte locale ne prouve pas l’authenticité.

library-gui-verification-pending = La comparaison historique avec la référence n’a pas été achevée.

library-gui-verification-matched = La référence correspondait lors de la publication. Cela ne garantit ni le contenu actuel ni l’authenticité.

library-gui-verification-mismatch = La référence ne correspondait pas. Le fichier n’a pas été publié comme complet et vérifié.

library-gui-file-validated-directory = Le dossier de destination a été contrôlé. Aucun contenu de fichier n’a été vérifié et aucune demande d’ouverture n’a été transmise au système.

library-gui-file-validated = L’identité et la taille actuelles ont été contrôlées. Le contenu n’a pas été vérifié et aucune demande d’ouverture n’a été transmise au système.

library-gui-file-submitted = Le système a accepté la demande explicite. L’ouverture ou l’affichage du fichier par une application n’est pas confirmé et le contenu n’a pas été vérifié.

library-gui-workspace = Bibliothèque

library-gui-heading = Bibliothèque et historique

library-gui-search-label = Rechercher par nom ou UUID, jusqu’à 256 octets

library-gui-refresh = Actualiser

library-gui-search-help = Saisissez un nom ou un UUID complet, puis appuyez sur Entrée ou sur Actualiser. Un UUID retiré affiche uniquement son reçu. Chaque page contient au plus 32 enregistrements. Les dates historiques manquantes restent indéterminées.

library-gui-query-draft = La recherche modifiée n’a pas encore été appliquée aux résultats.

library-gui-catalog-stale = Les résultats affichés sont les derniers connus ou ont changé. Actualisez depuis la première page. La recherche et la position sont conservées jusqu’à réception d’une réponse valide.

library-gui-local-pending = Action locale en attente. Aucune nouvelle demande d’ouverture ne sera envoyée avant le résultat.

library-gui-command-pending = En attente de la réponse du démon. La requête et l’enregistrement sélectionné sont conservés.

library-gui-local-slow = Le système prend du temps. L’action reste en attente. Changer de rubrique ne l’annule pas et ne la répète pas.

library-gui-results = Résultats de la bibliothèque

library-gui-empty = Aucun enregistrement. Modifiez le filtre ou la recherche, puis actualisez.

library-gui-receipt-help = Ce reçu technique ne conserve ni tâche exécutable ni emplacement de fichier. Modifiez la recherche pour consulter un autre enregistrement.

library-gui-first = Première page

library-gui-previous = Précédent

library-gui-next = Suivant

library-gui-file-scope = La réponse locale ne correspond pas à l’action demandée. Ne répétez pas automatiquement l’ouverture. Vérifiez son résultat.

library-gui-page-scope = La réponse de la bibliothèque ne correspond pas à la requête et à la page demandée. Actualisez la première page. Les résultats précédents sont conservés.

library-gui-retirement-scope-error = Le reçu ne correspond pas à l’enregistrement confirmé. Examinez cet UUID avant de décider d’un autre retrait.

library-gui-artifact-scope = La cible renvoyée ne correspond pas à l’enregistrement sélectionné. Actualisez la bibliothèque avant toute nouvelle action locale.

library-gui-unavailable = Ces résultats n’ont pas encore été lus. Connectez-vous au démon et choisissez Actualiser.

library-gui-page-empty = 0 / { $total } · r{ $revision }

library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }

library-gui-row-title = { $name } · { $state } · { $size }

library-gui-record-identity = { $name } · { $id } r{ $revision }

library-gui-retirement-identity = Retirer l’enregistrement « { $name } » · { $id } r{ $revision }

library-gui-history-order = Ordre dans l’historique : { $order } · { $date }

library-gui-value = { $value }

library-gui-destination = Destination : { $path }

library-gui-recorded-size = Taille enregistrée : { $size }

library-gui-hash-completion = SHA-256 à la fin du transfert : { $hash }

library-gui-hash-reference = SHA-256 de référence : { $hash }

library-gui-receipt = Enregistrement retiré · { $id } · r{ $previous } → r{ $revision } · reçu { $sequence }

library-tui-help-pending = En attente de l’opération, sans la répéter
    Ctrl+C/q Quitter le client sans annuler l’action système

library-tui-help-search = Entrée Rechercher un nom ou UUID  Échap Conserver le texte
    h et la virgule sont des caractères ordinaires pendant la saisie

library-tui-help-list = / Rechercher  t Filtre  n Plus anciens  b Plus récents
    Entrée Examiner  o Ouvrir  f Localiser  d Dossier  x Retirer
    r Actualiser la première page  Échap Retour  , Paramètres

library-tui-help-receipt = / Rechercher un nom ou UUID  r Actualiser  t Filtre
    Haut/Bas Faire défiler  Échap Retour  , Paramètres
    Reçu de l’opération en lecture seule

library-tui-help-inspect = Haut/Bas Faire défiler  o Ouvrir  f Localiser  d Dossier
    x Retirer  r Actualiser  Échap Bibliothèque  , Paramètres

library-tui-help-retire = x Confirmer le retrait de l’enregistrement
    Échap/Entrée Conserver l’enregistrement  Haut/Bas Faire défiler

library-tui-help-local = Tab Mode/Envoyer/Retour  Espace Changer de mode
    Haut/Bas Détails  Entrée Choisir  Échap Retour

library-tui-help-diagnostic = Haut/Bas Faire défiler  v/Échap/Entrée Revenir sans appliquer

library-tui-diagnostic-title = Diagnostic de la bibliothèque, contexte conservé

library-tui-diagnostic-open = v Lire le diagnostic complet et conserver le contexte

library-tui-search-label = Rechercher un nom ou un UUID

library-tui-query = { $filter } | { $search }

library-tui-draft-search = Recherche en cours de saisie : { $search }{ $cursor }

library-tui-page-range = r{ $revision } { $first }–{ $last } / { $total } enregistrements{ $stale }

library-tui-refresh-required = (actualisation requise)

library-tui-no-records = Aucun enregistrement correspondant. Appuyez sur t pour changer de filtre.

library-tui-loading = Chargement des enregistrements de la bibliothèque…

library-tui-record-retired = Enregistrement retiré

library-tui-receipt-revisions = Révision r{ $previous } → r{ $revision }

library-tui-receipt-sequence = Séquence du reçu : { $sequence }

library-tui-receipt-identity = Ce reçu conserve l’identifiant d’une opération acceptée.

library-tui-receipt-no-location = Il ne contient ni tâche exécutable ni emplacement de fichier.

library-tui-receipt-no-effects = Sa consultation ne lance aucun téléchargement et n’ouvre aucune application.

library-tui-receipt-other-query = Recherchez un nom ou un UUID complet pour consulter un autre enregistrement.

library-tui-bytes = Octets reçus : { $received } · Total en octets : { $total }

library-tui-unknown = inconnu

library-tui-history-order = Position dans l’historique : { $ordinal } · Date : { $date }

library-tui-historical-evidence = La publication et les empreintes se rapportent à l’état passé.

library-tui-action-identity-check = La présence et l’identité actuelles sont contrôlées sur demande explicite.

library-tui-no-content-recheck = L’ouverture et la vérification sans ouverture ne contrôlent pas de nouveau le contenu.

library-tui-local-hash = SHA-256 local : { $hash }

library-tui-reference-hash = SHA-256 de référence : { $hash }

library-tui-unavailable = indisponible

library-tui-not-supplied = non fourni

library-tui-verification = Vérification historique : { $verification }

library-tui-retire-title = Retirer l’enregistrement de la bibliothèque ?

library-tui-retire-file-kept = Le fichier téléchargé est conservé.

library-tui-retire-keys-kept = Les lignes de lot acceptées et les identifiants des requêtes sont conservés.

library-tui-retire-no-erasure = Ce retrait n’efface pas les données de façon sécurisée. L’historique peut subsister dans le WAL ou des sauvegardes antérieures.

library-tui-retire-confirm = [ x Retirer cet enregistrement ]

library-tui-retire-back = Échap/Entrée conserve l’enregistrement.

library-tui-local-identity = Les actions sur le fichier contrôlent l’identité enregistrée à l’origine.

library-tui-local-unverified = Le contenu actuel n’est pas vérifié.

library-tui-local-mode = Mode : { $mode }

library-tui-probe-submit = [ Vérifier sans ouvrir d’application ]

library-tui-dispatch-submit = [ Transmettre au système ]

library-tui-local-back = [ Revenir en conservant l’enregistrement ]

library-tui-probe-result = Vérification effectuée sans ouvrir d’application. Le contenu actuel n’a pas été vérifié.

library-tui-dispatch-result = Demande transmise au système. L’ouverture n’est pas confirmée et le contenu actuel n’a pas été vérifié.

library-tui-local-delayed = Action locale retardée. Elle a peut-être déjà été transmise. Attendez sans la répéter.

library-tui-retired-notice = Enregistrement retiré : { $id } r{ $revision }. Fichier conservé. Actualisez la première page.

library-tui-page-mismatch = Réponse inattendue pour cette page de la bibliothèque. Actualisez la première page.

library-tui-retirement-mismatch = Reçu de retrait inattendu. Conservez cette sélection et vérifiez-la avant de réessayer.

library-tui-target-mismatch = Cible de fichier inattendue. Actualisez l’enregistrement de la bibliothèque.

library-tui-local-mismatch = Résultat local inattendu. Vérifiez-le avant toute nouvelle action.

library-tui-no-published-file = Aucun fichier publié n’a été identifié dans l’historique. L’ouverture du dossier de destination est une action distincte (d).

library-tui-search-limit = La recherche accepte jusqu’à 256 octets, sans caractères de contrôle.

library-tui-cannot-retire = Seuls les enregistrements terminés ou annulés sans processus de travail peuvent être retirés. Annulez d’abord toute tâche récupérable.

library-tui-technical = L’opération a échoué. Conservez la sélection et examinez-la avant de réessayer. Détail technique éventuellement abrégé : { $detail }

library-cli-cursor-too-long = Le curseur dépasse 1 024 octets. Utilisez le curseur JSON fourni par la bibliothèque.

library-cli-cursor-invalid = Utilisez le curseur JSON fourni par la bibliothèque. Conservez la recherche, le filtre et la taille de page.

library-common-diagnostic-scroll = Haut/Bas Faire défiler | F5 Examiner le même UUID | Échap Retour

library-gui-archive-empty = Vos téléchargements terminés apparaîtront ici.

library-gui-history-empty = Votre historique de téléchargements est encore vide.
