downloads-link-archive-file = Collez le lien direct du fichier ou sélectionnez un fichier de la collection dans Liens.
downloads-link-gofile = Copiez le lien de téléchargement direct du fichier sur GoFile et collez-le ici.
downloads-link-onefichier = Patientez ou terminez la vérification sur 1fichier, puis collez le lien de téléchargement.
downloads-gui-other = Plus d’options
downloads-link-invalid = Collez le lien complet du fichier.
downloads-link-single = Utilisez le lien public d’un seul fichier sans mot de passe.
downloads-link-mega-key = Copiez le lien MEGA complet avec la clé après #.
downloads-link-private = Ouvrez le lien dans le navigateur et vérifiez que le téléchargement est possible sans connexion.
downloads-link-quota = Le site limite les téléchargements. Réessayez plus tard.
downloads-link-temporary = MEGA est indisponible. Réessayez plus tard.
downloads-link-integrity = Ce fichier ne correspond pas au lien MEGA. Vérifiez le lien et téléchargez à nouveau.
## Downloads. Missing translations use the English catalog.

downloads-section-downloads = Téléchargements

downloads-section-links = Liens

downloads-section-queues = Files d’attente

downloads-section-automations = Automatisations

downloads-section-settings = Paramètres

downloads-section-library = Bibliothèque

downloads-state-held = Enregistré dans la file

downloads-state-queued = En attente

downloads-state-transferring = Téléchargement en cours

downloads-state-pausing = Mise en pause

downloads-state-paused = En pause

downloads-state-cancelling = Annulation en cours

downloads-state-finalizing = Finalisation en cours

downloads-state-completed = Terminé

downloads-state-cancelled = Annulé

downloads-state-failed = Échec

downloads-state-interrupted = Interrompu

downloads-control-start = Démarrer

downloads-control-pause = Mettre en pause

downloads-control-resume = Reprendre

downloads-control-retry = Réessayer

downloads-control-cancel = Annuler

downloads-control-renew-source = Renouveler la source

downloads-control-replace-source = Remplacer la source

downloads-control-set-policy = Appliquer la politique

downloads-control-set-mirrors = Appliquer les miroirs

downloads-control-set-job-queue = Affecter à une file

downloads-control-apply-job-options = Appliquer les options

downloads-phase-awaiting-ack = En attente de confirmation

downloads-phase-awaiting-barrier = En attente de la synchronisation des écritures

downloads-phase-indeterminate = Résultat non confirmé. Vérifiez l’état actuel.

downloads-phase-settled = État confirmé

downloads-phase-rejected = Requête rejetée

downloads-phase-reconciled = État consulté. L’acceptation initiale reste non établie.

downloads-mode-auto = Automatique

downloads-mode-sequential = Séquentiel

downloads-mode-manual = Manuel

downloads-verification-not-requested = Aucune référence externe de vérification

downloads-verification-pending = Comparaison SHA-256 en attente

downloads-verification-matched = Correspond à la référence fournie

downloads-verification-mismatch = Ne correspond pas à la référence fournie

downloads-reason-abbreviated = Détail public de la mesure abrégé. L’enregistrement privé est conservé.

downloads-reason-sequential = Un flux au démarrage ou en transfert séquentiel

downloads-reason-measuring = Mesure en cours avant d’augmenter le nombre de flux

downloads-reason-exploring = Essai de flux supplémentaires, conservés seulement en cas de gain mesuré

downloads-reason-gain-confirmed = Des flux supplémentaires ont amélioré le débit sur deux périodes de mesure

downloads-reason-no-gain = Nombre de flux réduit après absence de gain mesuré

downloads-reason-errors = Nombre de flux réduit après des erreurs de transfert

downloads-reason-disk = En attente du processus d’écriture et de ses points de contrôle

downloads-reason-writer-observed = Attente d’écriture observée. Vérification de sa persistance en cours.

downloads-reason-rate = En attente du débit autorisé ou d’une limitation du serveur

downloads-reason-resource = Limité par les ressources partagées

downloads-reason-remaining = Trop peu de données restantes pour justifier davantage de flux

downloads-reason-manual = Plafond configuré, sous réserve des limites partagées

downloads-reason-cooling = Attente avant un nouvel essai de concurrence

downloads-reason-unknown = Mesures insuffisantes

downloads-resume-held = Enregistré en file en attendant Démarrer. Le serveur n’a pas été contacté et aucun fichier n’a été créé.

downloads-resume-candidate = Reprise possible. Le moteur vérifiera le fichier et la version du serveur avant de réutiliser les octets.

downloads-resume-unavailable = Aucun point de contrôle utilisable pour la reprise. Redémarrer de zéro nécessite une action explicite.

downloads-error-technical = Détail technique éventuellement abrégé : { $detail }. Vérifiez l’état avant d’agir de nouveau.

downloads-cli-field = { $label }: { $value }

downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }

downloads-cli-unknown = inconnu

downloads-cli-unlimited = Illimité

downloads-cli-queue-priority = File et priorité

downloads-cli-applied-policy = Politique appliquée

downloads-cli-applied-directory = Dossier appliqué

downloads-cli-destination = Destination

downloads-cli-origin = Origine

downloads-cli-durable-bytes = Octets enregistrés sur disque

downloads-cli-generation = Génération

downloads-cli-policy = Mode : { $mode } · Plafond de flux : { $streams } · Plafond de débit par tâche : { $rate }

downloads-cli-metrics = Débit utile : { $rate } · Flux actifs : { $streams } · Temps restant estimé : { $eta }

downloads-cli-engine-decision = Décision du moteur

downloads-cli-mirrors = Miroirs (redémarrage à zéro, référence SHA-256 conservée)

downloads-cli-verification = Vérification

downloads-cli-reference = SHA-256 de référence fourni

downloads-cli-calculated = SHA-256 calculé

downloads-cli-fingerprint-only = Empreinte locale, sans comparaison avec une référence.

downloads-cli-no-authenticity = Une correspondance confirme l’égalité avec la référence fournie sans établir l’authenticité.

downloads-error-conflict = La tâche a changé depuis la dernière lecture. Actualisez ses détails et vérifiez l’action avant d’envoyer une nouvelle demande. Code : { $code }.

downloads-error-state = Cette action est indisponible dans l’état actuel. Actualisez les détails et conservez la demande initiale jusqu’à ce que son résultat soit connu. Code : { $code }.

downloads-error-not-found = Cet enregistrement n’est plus disponible. Actualisez le catalogue. Ce résultat ne crée ni ne relance de téléchargement. Code : { $code }.

downloads-error-resume = La reprise ne peut pas encore être confirmée comme sûre. Vérifiez l’état et quelles données sont enregistrées sur disque avant de décider de recommencer à zéro. Code : { $code }.

downloads-error-integrity = Le contrôle d’intégrité a détecté une différence. Conservez les données et vérifiez le fichier et la référence avant de reprendre ou de recommencer. Code : { $code }.

downloads-error-resource-unavailable = Le serveur n’a pas trouvé le fichier. Vérifiez le lien d’origine, puis utilisez Changer le lien pour le remplacer. Code : { $code }.

downloads-error-network = Le transfert a été interrompu. Vérifiez la connexion et l’état confirmé avant de réessayer. La progression affichée ne garantit pas que les octets sont enregistrés sur disque. Code : { $code }.

downloads-error-destination = La destination existe et ne sera pas écrasée. Choisissez une autre destination ou examinez le fichier existant avant de continuer. Code : { $code }.

downloads-error-storage = Une opération de stockage n’a pas pu être confirmée. Redémarrez le daemon pour réconcilier l’état, puis vérifiez le disque et les permissions avant de reprendre. Code : { $code }.

downloads-cli-schedule-review = Planification à vérifier, nouvelles admissions bloquées. Utilisez schedule get ou schedule disable. La commande manuelle du profil peut néanmoins autoriser l’admission.

downloads-cli-control-view = Vue de contrôle : résidentes / enregistrements : { $resident } / { $total } · Actives : { $active }

downloads-cli-resident-only = Cette liste contient uniquement les tâches résidentes. Utilisez liquid jobs list pour parcourir tout le catalogue.

downloads-cli-empty = Aucun téléchargement. Utilisez liquid add ou liquid tui.

downloads-cli-accepted = Opération acceptée.

downloads-cli-all = Tous

downloads-cli-catalog = Catalogue : { $shown } / { $total } · État : { $filter } · File : { $queue }

downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }

downloads-cli-search = Recherche littérale

downloads-cli-older = Plus anciens

downloads-cli-newer = Plus récents

downloads-cli-help-add = Ajouter un téléchargement HTTP/HTTPS au démon du profil.

downloads-cli-help-list = Consulter les tâches résidentes et l’état des commandes. jobs list parcourt le catalogue.

downloads-cli-help-inspect = Consulter les détails et l’état confirmé d’une tâche par UUID.

downloads-cli-help-start = Démarrer explicitement une tâche enregistrée en file.

downloads-cli-help-pause = Demander la suspension et la fin des écritures. Le reçu seul ne confirme pas l’état suspendu.

downloads-cli-help-resume = Demander la reprise après revalidation du fichier et du serveur.

downloads-cli-help-retry = Redémarrer explicitement de zéro.

downloads-cli-help-cancel = Annuler la tâche en conservant les données selon son état.

downloads-cli-help-jobs = Parcourir le catalogue par pages ou vérifier une action pour des révisions précises de téléchargements.

downloads-cli-help-jobs-list = Consulter jusqu’à 32 tâches par page avec filtres, recherche et curseurs.

downloads-tui-waiting-for-daemon-confirmation = En attente de confirmation du démon.

downloads-tui-waiting-for-the-write-barrier-no-final = En attente de la fin des écritures. Aucun état final n’est encore confirmé.

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = Résultat indéterminé. F5 examine le même UUID. Attendez avant de répéter l’action.

downloads-tui-current-state-inspected-the-original-acceptance-is = État actuel consulté. L’acceptation initiale n’est pas confirmée.

downloads-tui-add-download = Ajouter un téléchargement

downloads-tui-details = Détails

downloads-tui-recovering-inspection-is-available-wait-before-changing = Récupération en cours. Les détails sont accessibles. Attendez avant de modifier les tâches.

downloads-tui-waiting-for-confirmation = En attente de confirmation…

downloads-tui-pausing-saving-pending-writes = Suspension en cours, enregistrement des écritures restantes…

downloads-tui-s-start = s Démarrer

downloads-tui-p-pause = p Mettre en pause

downloads-tui-r-resume = r Reprendre

downloads-tui-r-restart = R Recommencer

downloads-tui-u-change-link = u Changer le lien

downloads-tui-o-o-policy = o/O Politique

downloads-tui-v-queue = v File d’attente

downloads-tui-m-mirrors = m Miroirs

downloads-tui-c-cancel = c Annuler

downloads-tui-the-profile-is-recovering-keep-the-draft = Le profil est en cours de récupération. Conservez le brouillon et attendez. Les enregistrements restent consultables.

downloads-tui-the-record-is-retired-keep-the-draft = L’enregistrement a été retiré. Conservez le brouillon et consultez son reçu dans la bibliothèque.

downloads-tui-record-continuity-was-lost-inspect-this-uuid = La continuité de l’enregistrement a été perdue. Examinez cet UUID avant d’appliquer les modifications.

downloads-tui-inspect-the-pending-action-s-result-first = Examinez d’abord le résultat de l’action en attente.

downloads-tui-pause-the-job-to-edit-it-mirrors = Suspendez la tâche pour la modifier. Les miroirs nécessitent une référence SHA-256 fournie.

downloads-tui-cancellation-is-unavailable-in-this-state = L’annulation est indisponible dans cet état.

downloads-tui-pause-or-stop-the-job-before-changing = Suspendez ou arrêtez la tâche avant de changer son lien.

downloads-tui-no-candidate-checkpoint-r-can-restart-from = Aucun point de contrôle utilisable. R redémarre de zéro si l’état le permet.

downloads-tui-action-unavailable-in-this-state-wait-for = Action indisponible dans cet état. Attendez la confirmation ou consultez les détails.

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    Agrandissez le terminal à 40 × 14 minimum.
    q Fermer le client

downloads-tui-filter-queues = Filtrer les files

downloads-tui-apply-options = Appliquer les options

downloads-tui-queue-and-options = File et options

downloads-tui-add-download-2 = Ajouter un téléchargement

downloads-tui-help = Aide

downloads-tui-connected = Connecté

downloads-tui-connecting = Connexion en cours...

downloads-tui-cancel-this-download = Annuler ce téléchargement ?

downloads-tui-the-transfer-will-stop-the-partial-file = Le transfert s’arrêtera. Le fichier partiel sera conservé.

downloads-tui-c-confirm-cancellation-esc-back = c Confirmer l’annulation  Échap Retour

downloads-tui-restart-from-zero = Redémarrer de zéro ?

downloads-tui-the-previous-partial-file-is-kept = L’ancien fichier partiel est conservé.

downloads-tui-r-confirm-restart-esc-back = R Confirmer le redémarrage  Échap Retour

downloads-tui-downloads-will-continue-in-the-daemon = Les transferts se poursuivront.

downloads-tui-q-enter-close-client-esc-back = q/Entrée Fermer le client  Échap Retour

downloads-tui-f7-automations-weekly-schedule = F7          Automatisations : planification hebdomadaire

downloads-tui-f6-manual-profile-control-in-downloads = F6          Contrôle manuel du profil dans Téléchargements

downloads-tui-a-add-an-http-https-download = a           Ajouter un téléchargement HTTP/HTTPS

downloads-tui-settings-keeps-the-current-form = ,           Paramètres, conserver le formulaire actuel

downloads-tui-literal-name-uuid-search-enter-applies = /           Recherche littérale par nom/UUID, Entrée applique

downloads-tui-t-state-f-queue-newer-older-f5 = t État  f File  [ Plus récents  ] Plus anciens  F5 Première page

downloads-tui-up-down-select-pageup-pagedown-scroll = Haut/Bas    Sélectionner, Page préc./suiv. pour faire défiler

downloads-tui-enter-inspect-selection = Entrée      Examiner la sélection

downloads-tui-c-cancel-selection-with-confirmation = c           Annuler la sélection avec confirmation

downloads-tui-s-start-a-job-saved-in-queue = s           Démarrer une tâche enregistrée en file

downloads-tui-p-pause-and-save-pending-writes = p           Suspendre et enregistrer les écritures en attente

downloads-tui-r-resume-after-revalidation = r           Reprendre après revalidation

downloads-tui-r-restart-from-zero-confirm = R           Redémarrer de zéro avec confirmation

downloads-tui-u-change-link-and-restart-confirm = u           Changer de lien et redémarrer avec confirmation

downloads-tui-o-m-policy-mirrors = o / m       Politique / miroirs

downloads-tui-g-shared-profile-limits = g           Limites partagées du profil

downloads-tui-tab-next-field-in-the-form = Tab         Champ suivant du formulaire

downloads-tui-ctrl-u-clear-the-field-being-edited = Ctrl+U      Vider le champ en cours de modification

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Ctrl+C  Se déconnecter sans arrêter les tâches

downloads-tui-esc-enter-back = Échap/Entrée Retour

downloads-tui-selected-uuid-outside-page-enter-inspects = UUID sélectionné hors de cette page. Entrée affiche ses détails.

downloads-tui-f5-inspect-this-uuid = F5 Examiner cet UUID

downloads-tui-awaiting-acknowledgement-durable-barrier = En attente de confirmation ou de synchronisation des écritures

downloads-tui-q-ctrl-c-close-client = q/Ctrl+C Fermer le client

downloads-tui-n-prepare-new-download-esc-keep-receipt = n Préparer un nouveau téléchargement
    Échap Conserver le reçu et revenir

downloads-tui-search-type-enter-apply-esc-finish-editing = Recherche : saisir  Entrée Appliquer  Échap Terminer la saisie

downloads-tui-r-confirm-restart-esc-enter-back = R Confirmer le redémarrage  Échap/Entrée Retour

downloads-tui-c-confirm-cancellation-esc-enter-back = c Confirmer l’annulation  Échap/Entrée Retour

downloads-tui-q-enter-close-client-esc-back-2 = q/Entrée Fermer le client  Échap Retour

downloads-tui-esc-enter-back-2 = Échap/Entrée Retour

downloads-tui-f5-refresh-h-library-esc-back-q = F5 Actualiser  h Bibliothèque  Retour arrière/Échap Retour  q Quitter

downloads-tui-f6-profile-a-add-l-links-b = F6 Profil  a Ajouter  l Liens  b Files
    h Bibliothèque  , Paramètres  / Rechercher  g ? q

downloads-tui-schedule-review-disable-f7-blocked = Planification : F7 vérifier/désactiver | bloqué

downloads-tui-profile-status-pending-f6 = État du profil en attente | F6

downloads-tui-profile-pausing-f6-barriers = Suspension du profil | F6 | écritures en attente

downloads-tui-profile-paused-f6-queue-waiting = Profil suspendu | F6 | file en attente

downloads-tui-all = Tous

downloads-tui-unavailable = Indisponible

downloads-tui-loading = Chargement

downloads-tui-error = Erreur

downloads-tui-changed-f5 = Modifié : F5

downloads-tui-draft-search-enter-applies = Recherche en brouillon : Entrée applique

downloads-tui-reading-the-daemon-catalog = Chargement des téléchargements…

downloads-tui-f5-retries-no-resident-jobs-does-not = Appuyez sur F5 pour actualiser.

downloads-tui-no-rows-in-this-scope = Aucune ligne dans cette sélection.

downloads-tui-review-search-state-queue-or-press-f5 = Vérifiez la recherche, l’état ou la file, ou appuyez sur F5 pour afficher la première page.

downloads-tui-your-next-download-starts-here = Votre prochain téléchargement commence ici.

downloads-tui-press-a-to-enter-a-url-and = Appuyez sur a pour saisir une URL et un fichier de destination.

downloads-tui-the-same-queue-is-available-on-the = La même file est disponible sur le bureau.

downloads-tui-record-retired-f5-refreshes = Enregistrement retiré, F5 pour actualiser

downloads-tui-wait-review-schedule = Attente : vérifier la planification

downloads-tui-wait-profile-pause = Attente : profil suspendu

downloads-tui-name = Nom

downloads-tui-state-received = État / reçu

downloads-tui-state = État

downloads-tui-received-total = Reçu / total

downloads-tui-record-retired = Enregistrement retiré

downloads-tui-it-contains-no-executable-job-or-file = Il ne contient ni tâche exécutable ni emplacement de fichier.

downloads-tui-h-library-f5-inspect-receipt-esc-back = h Bibliothèque  F5 Examiner le reçu  Retour arrière/Échap Retour

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5 examine de nouveau le même UUID. Échap conserve la sélection et revient en arrière.

downloads-tui-unknown = inconnu

downloads-tui-saving-pending-writes-before-confirming-the-pause = Enregistrement des écritures restantes avant de confirmer la suspension.

downloads-tui-calculated-sha-256 = SHA-256 calculé :

downloads-tui-supplied-reference-sha-256 = SHA-256 de référence fourni :

downloads-tui-a-match-does-not-establish-authenticity = Une correspondance n’établit pas l’authenticité.

downloads-tui-local-fingerprint-without-reference-comparison = Empreinte locale sans comparaison avec une référence.

downloads-tui-public-diagnostic-abbreviated-private-record-retained = Diagnostic public abrégé. L’enregistrement privé est conservé.

downloads-tui-esc-back = Retour arrière/Échap Retour

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = Récupération en cours : { $count }

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = Reçu : { $received } o · Durable : { $durable } o

downloads-tui-filter-all = Tous

downloads-tui-page-newer = Plus récents

downloads-tui-page-older = Plus anciens

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t État  f File  [ { $newer }  ] { $older }  F5

downloads-tui-size-unknown = inconnu

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = Personnalisé

downloads-tui-origin-global = Valeur globale héritée

downloads-tui-origin-global-revision = Global r{ $revision }

downloads-tui-origin-profile = Profil { $id } r{ $revision }

downloads-tui-origin-batch = Lot { $id } r{ $revision }

downloads-tui-origin-queue = Valeur héritée de la file { $id } r{ $revision }

downloads-tui-origin-mixed = Sources par champ

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = Chargement de l’enregistrement…

downloads-tui-record-unavailable = Enregistrement indisponible dans cette vue.

downloads-tui-loading-record-revision = Chargement de la révision de l’enregistrement…

downloads-tui-record-observation = Dernière révision observée de l’enregistrement

downloads-tui-metrics = { $rate } | { $streams ->
        [one] { $streams } flux
       *[other] { $streams } flux
    } | Temps restant { $eta }

downloads-tui-job-id = ID : { $id }

downloads-tui-detail-destination = Destination : { $value }

downloads-tui-detail-source = Origine : { $value }

downloads-tui-detail-received = Reçu : { $value }

downloads-tui-detail-durable = Octets enregistrés durablement : { $bytes }

downloads-tui-detail-generation = Génération : { $generation }

downloads-tui-priority-low = Basse

downloads-tui-priority-normal = Normale

downloads-tui-priority-high = Haute

downloads-tui-detail-queue = File et priorité : { $id } / { $priority }

downloads-tui-detail-policy-origin = Politique appliquée : { $origin }

downloads-tui-detail-directory-origin = Dossier appliqué : { $origin }

downloads-tui-origin-mode = Mode : { $origin }

downloads-tui-origin-streams = Flux : { $origin }

downloads-tui-origin-rate = Débit : { $origin }

downloads-tui-detail-verification = Vérification : { $value }

downloads-tui-public-technical-message = Détail technique public : { $value }

downloads-tui-public-technical-action = Action technique publique : { $value }

downloads-tui-detail-transfer-policy = Mode : { $mode } · Plafond : { $ceiling }

downloads-tui-rate-unlimited = aucun plafond propre à la tâche (les plafonds partagés s’appliquent)

downloads-tui-detail-rate-cap = Plafond de débit de la tâche : { $rate }

downloads-tui-detail-mirrors = Miroirs (reprise à zéro, SHA-256 requis) : { $value }

downloads-gui-all-queues = Toutes les files

downloads-gui-alternatives = Sources de remplacement…

downloads-gui-applied-policy = Politique appliquée

downloads-gui-back = Retour

downloads-gui-cancel-confirm = Confirmer l’annulation

downloads-gui-cancel-confirm-label = Confirmer l’annulation du téléchargement

downloads-gui-cancel-download = Annuler le téléchargement

downloads-gui-catalog-draft = Appuyez sur Entrée dans le champ de recherche pour appliquer les modifications.

downloads-gui-catalog-pending = Actualisation des téléchargements…

downloads-gui-catalog-stale = Le catalogue a changé. Actualisez depuis la première page. La recherche et les détails sont conservés.

downloads-gui-change-link = Changer le lien…

downloads-gui-concurrency-label = Choix du nombre de flux

downloads-gui-connected = Connecté

downloads-gui-connected-stale = Connecté · état périmé

downloads-gui-connecting = Connexion en cours…

downloads-gui-control-barrier = En attente de la fin des écritures. Aucun état final n’est encore confirmé.

downloads-gui-control-indeterminate = Résultat indéterminé. Vérifiez l’état actuel avant de réessayer.

downloads-gui-control-reconciled = État actuel consulté. La demande initiale reste non confirmée.

downloads-gui-destination = Destination

downloads-gui-destination-origin = Origine de la destination

downloads-gui-detail-elsewhere = Les détails sélectionnés concernent un élément hors de cette page. Changer de page ne l’annule pas et ne le retire pas.

downloads-gui-diagnostic-abbreviated = Diagnostic public abrégé. L’enregistrement privé est conservé.

downloads-gui-durable-label = Enregistré durablement sur disque

downloads-gui-empty-help = Modifiez le filtre ou la recherche puis actualisez, ou ajoutez un lien ci-dessus.

downloads-gui-empty-title = Aucun téléchargement dans ces résultats

downloads-gui-eta-label = Temps restant estimé

downloads-gui-eta-unavailable = Aucune estimation fiable

downloads-gui-expected-sha256 = Référence SHA-256 fournie

downloads-gui-field-options = Options effectives par champ…

downloads-gui-filter-by-queue = Filtrer les téléchargements par file

downloads-gui-filter-by-state = Filtrer les téléchargements par état

downloads-gui-inspect-by-id = Détails par UUID

downloads-gui-inspected-id = UUID examiné

downloads-gui-inspection-not-observed = Cet UUID ne figure pas dans l’état de contrôle observé. Actualisez pour consulter son enregistrement. Son absence ne prouve pas son retrait.

downloads-gui-inspection-unconfirmed = Détails non confirmés

downloads-gui-list-keyboard = Les flèches déplacent la sélection entre les lignes. Espace marque ou démarque un téléchargement. Vous pouvez aussi utiliser le bouton Marquer de chaque ligne, puis choisir une action à vérifier. Entrée ouvre la vue d’ensemble. S démarre une tâche enregistrée, P la suspend, R la reprend et Maj+R ouvre le redémarrage.

downloads-gui-loading-help = Lecture de la file et de l’historique de ce profil.

downloads-gui-loading-title = Chargement des téléchargements

downloads-gui-local-sha256 = Empreinte SHA-256 locale

downloads-gui-lookup-label = Recherche d’enregistrement

downloads-gui-lookup-pending = Lecture de l’UUID sélectionné. Les détails précédents sont conservés jusqu’à réception de la réponse.

downloads-gui-mirrors-empty = Aucune source de remplacement configurée

downloads-gui-mirrors-label = Origines de remplacement

downloads-gui-newer = Plus récents

downloads-gui-older = Plus anciens

downloads-gui-operation-busy = Attendez la confirmation de l’opération en cours avant d’en envoyer une autre.

downloads-gui-options = Options…

downloads-gui-origin = Origine

downloads-gui-overview = Vue d’ensemble

downloads-gui-overview-accessible = Vue d’ensemble du téléchargement

downloads-gui-pausing = Mise en pause…

downloads-gui-payload-cap-label = Plafond de données utiles

downloads-gui-payload-unlimited = Aucune limite par tâche

downloads-gui-queue-options = File et priorité…

downloads-gui-queue-priority-label = File / priorité

downloads-gui-queue-unavailable = File indisponible

downloads-gui-received = Reçu

downloads-gui-recovery-cancelled = Téléchargement annulé. Redémarrer de zéro conserve le fichier temporaire précédent.

downloads-gui-recovery-held = Enregistré en file. Le téléchargement attend Démarrer. Vous pouvez modifier ses options ou l’annuler.

downloads-gui-recovery-mismatch = L’empreinte ne correspond pas à la référence. Le fichier temporaire est conservé et n’a pas été publié. Vérifiez la référence avant de relancer le téléchargement.

downloads-gui-recovery-pausing = Enregistrement des écritures en attente avant la suspension.

downloads-gui-recovery-resumable = Les données enregistrées pourraient être réutilisées. La reprise vérifiera de nouveau le fichier et le serveur avant de continuer.

downloads-gui-recovery-unavailable = Aucun point de reprise valide. Vous pouvez redémarrer de zéro et conserver le fichier temporaire précédent.

downloads-gui-refresh = Actualiser

downloads-gui-refresh-first = Actualiser la première page

downloads-gui-resources = Ressources

downloads-gui-resources-accessible = Limites du profil et utilisation logique du stockage

downloads-gui-restart = Recommencer à zéro…

downloads-gui-restart-confirm = Confirmer le redémarrage

downloads-gui-restart-confirm-label = Confirmer le redémarrage de zéro

downloads-gui-retired-label = Enregistrement retiré

downloads-gui-retired-record = Enregistrement retiré

downloads-gui-retry-stale = La tâche a changé ou la connexion a été perdue. Vérifiez son état avant de redémarrer.

downloads-gui-search = Rechercher

downloads-gui-search-accessible = Rechercher les téléchargements par nom ou UUID. Entrée applique la recherche.

downloads-gui-sections = Rubriques

downloads-gui-settings-shortcut = Paramètres, Ctrl+virgule

downloads-gui-status = État

downloads-gui-record-inspected = Enregistrement examiné · Révision { $revision }

downloads-gui-streams-label = Flux actifs / plafond

downloads-gui-switch-language = Changer de langue

downloads-gui-throughput-label = Débit utile

downloads-gui-transfer-mode = Mode de transfert

downloads-gui-unread-help = Vérifiez la connexion au service local et actualisez la liste.

downloads-gui-unread-title = Téléchargements indisponibles

downloads-gui-verification-label = Comparaison

downloads-gui-your-downloads = Vos téléchargements

downloads-gui-inspect-current = Examiner l’état actuel

downloads-gui-job-operation = Opération sur la tâche

downloads-gui-keyboard-help = Ctrl+N Ajouter · Ctrl+F Rechercher · ↑↓ Sélectionner · Entrée Détails · Ctrl+Page préc./suiv. Plus récents/anciens · Ctrl+R Première page · S Démarrer · P Suspendre · R Reprendre. Fermer laisse les téléchargements en cours.

downloads-gui-pending-configuration = En attente de la confirmation de configuration. Les champs modifiés sont conservés.

downloads-gui-pending-links = En attente de la confirmation du lot dans Liens. Ses entrées et ce brouillon de téléchargement sont conservés.

downloads-gui-pending-resources = En attente de la confirmation des ressources. Les champs modifiés sont conservés.

downloads-gui-reconnect = Se reconnecter

downloads-gui-reconnected-catalog = Connexion rétablie. Actualisez le catalogue. La page et la recherche sont conservées.

downloads-gui-reconnected-detail = Connexion rétablie. Examinez de nouveau cet UUID. Son dernier état connu est conservé.

downloads-gui-actions-aria = Actions : { $name }

downloads-gui-cancel-description = Annuler : { $name }. Ce téléchargement s’arrêtera. Le fichier partiel et les fichiers terminés seront conservés.

downloads-gui-close = Fermer

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · Enregistrement retiré r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = Tous

downloads-gui-filter-state = État : { $state }

downloads-gui-inspection-error = { $detail } Actualisez cet enregistrement pour réessayer sans lancer de téléchargement.

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = Lot { $id } r{ $revision }

downloads-gui-origin-custom = Personnalisé

downloads-gui-origin-global = Valeur globale héritée

downloads-gui-origin-global-revision = Global r{ $revision }

downloads-gui-origin-mixed = Sources par champ

downloads-gui-origin-profile = Profil { $id } r{ $revision }

downloads-gui-origin-queue = Valeur héritée de la file { $id } r{ $revision }

downloads-gui-payload-cap = { $rate } octets/s

downloads-gui-policy-origins = Mode : { $mode } · Flux : { $streams } · Débit : { $rate }

downloads-gui-priority-high = Haute

downloads-gui-priority-low = Basse

downloads-gui-priority-normal = Normale

downloads-gui-problem-technical = Extrait non traduit du diagnostic initial : { $message } · Action initiale : { $action }

downloads-gui-profile-summary = Profil : { $profile } · Actives : { $active }

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received } / total inconnu

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = Récupération des tâches en attente : { $pending }. Attendez la fin avant de modifier un téléchargement.

downloads-gui-retired-detail = Enregistrement retiré · { $id } · r{ $previous } → r{ $revision } · reçu { $sequence }. Le reçu s’ouvrira dans la bibliothèque à la fin de l’action en attente. Il n’y a aucune tâche exécutable.

downloads-gui-retry-description = Redémarrer : { $name }. Le téléchargement repartira de zéro. Le fichier temporaire précédent sera conservé séparément. Reçu : { $received } · Durable sur disque : { $durable }.

downloads-gui-row-retired = Enregistrement retiré { $id }. Examinez son reçu ou actualisez le catalogue.

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = Résultats : { $filter }

downloads-gui-scope-queue = Résultats : { $filter } · File { $queue }

downloads-gui-scope-queue-search = Résultats : { $filter } · File { $queue } · Recherche : { $search }

downloads-gui-scope-search = Résultats : { $filter } · Recherche : { $search }

downloads-gui-search-placeholder = Rechercher par nom ou UUID

downloads-gui-shown = Affichés : { $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }

downloads-units-size = { $amount } { $unit }

downloads-units-rate = { $amount } { $unit }/s

downloads-units-seconds = { $seconds } s

downloads-units-minutes = { $minutes } min { $seconds } s

downloads-units-hours = { $hours } h { $minutes } min { $seconds } s

downloads-gui-keyboard-settings = Tab parcourt Transfert, Profils, Ressources et Intégration au navigateur · Ctrl+virgule ouvre les paramètres.

downloads-gui-keyboard-library = Ctrl+F Rechercher · ↑↓ Sélectionner · Entrée Examiner · Échap Retour. Ouvrir et afficher sont des actions explicites. Retirer un enregistrement conserve les fichiers.

downloads-gui-keyboard-schedule = Tab parcourt les jours, heures, fuseau et actions · Ctrl+Entrée enregistre sans activer · Ctrl+Maj+P demande un aperçu · F5 actualise l’état et la révision en conservant les champs · Échap revient en conservant le brouillon. Désactiver ne reprend pas le profil.

downloads-gui-keyboard-queues = Ctrl+Maj+Q Files · Tab Commande suivante · Échap Retour. La priorité régit l’admission sans changer la bande passante. Le démon continue après fermeture.

downloads-gui-keyboard-links = Ctrl+Maj+N Liens · Ctrl+O Importer des fichiers · Ctrl+Entrée Vérifier · ↑↓ Ligne · Espace Inclure · Entrée Modifier · Échap Retour. Importer ou coller ne démarre pas les téléchargements.

downloads-gui-compact-exact = { $compact } ({ $exact })

downloads-cli-wait-detached = Client déconnecté. Le démon conserve la tâche.

downloads-cli-wait-timeout = Délai d’attente expiré. Le démon conserve la tâche.

completion-cli-about = Écrire un script de complétion sur stdout. Sa génération ne l’installe pas et ne démarre pas le démon.

completion-cli-shell = Interpréteur qui chargera le script.

completion-cli-script-only = Les complétions sont des scripts shell. Omettez --json pour en générer un.

completion-cli-write-failed = Impossible d’écrire le script de complétion

completion-cli-no-directory-match = Aucun dossier correspondant

downloads-help-root = Liquid — téléchargements gérés par un démon local

downloads-help-exits = Quitter la TUI ou interrompre --wait déconnecte le client et conserve la tâche. Codes de sortie : 0 succès, 1 échec, 2 arguments, 3 intervention, 4 démon/protocole, 5 délai expiré.

downloads-help-url = URL source HTTP/HTTPS.

downloads-help-output = Chemin du fichier de destination. Les fichiers existants ne sont jamais écrasés.

downloads-help-queue = UUID de la file. Les champs omis héritent de leurs valeurs.

downloads-help-queue-revision = Révision de la file lors de la première admission. Si elle est omise, la lire pour rapprocher les nouvelles tentatives.

downloads-help-filename = Nom du fichier dans le dossier hérité. N’indiquez pas de chemin.

downloads-help-sha = Référence SHA-256 de 64 chiffres hexadécimaux. Une correspondance est exigée avant la publication.

downloads-help-hold = Enregistrer sans démarrer. Exécutez liquid start UUID pour commencer le téléchargement.

downloads-help-wait = Attendre le résultat. Une suspension renvoie le code 3. Ctrl+C déconnecte uniquement le client.

downloads-help-timeout = Durée de --wait en secondes, de 1 à 31536000. Le téléchargement continue après expiration.

downloads-help-inherit-mode = Hériter du mode de transfert.

downloads-help-inherit-streams = Hériter du plafond de flux.

downloads-help-inherit-rate = Hériter du plafond de débit. --rate 0 supprime le plafond propre à la tâche.

downloads-help-filter-scope = Filtrer la liste sans modifier les tâches.

downloads-help-filter-missing = Indisponible : { $id }

downloads-error-rate-scope-capacity = Les limites de débit sont en cours d’utilisation ou leur crédit se reconstitue. Patientez et vérifiez la tâche avant de réessayer. Code : { $code }.

downloads-error-rate-scope-in-use = Un autre transfert de cette tâche utilise encore sa limite de débit. Attendez sa fin et actualisez l’état. Code : { $code }.

downloads-reason-queue-wait = Un flux attend le débit autorisé par la file.

downloads-reason-budget-wait = Un flux attend un budget de débit local.

downloads-cli-signal-unavailable = Impossible d’écouter le signal d’interruption. Le démon continue de fonctionner.

downloads-selection-mark = Marquer

downloads-selection-marked-row = Marqué · { $row }

downloads-selection-unmark = Démarquer

downloads-selection-review = Vérifier la sélection

downloads-selection-apply = Appliquer

downloads-selection-clear = Effacer la sélection

downloads-selection-back = Revenir sans envoyer

downloads-selection-close = Fermer

downloads-selection-notice = Seules les révisions listées sont concernées. Chaque téléchargement possède son résultat. Une suspension acceptée peut encore attendre les écritures sur disque.

downloads-selection-waiting = En attente du reçu du démon.

downloads-selection-unconfirmed = Résultat non confirmé. Examinez chaque UUID marqué avant de décider de la suite. Effacer cette vue n’annule ni ne répète la commande.

downloads-selection-result-title = Résultats de la sélection

downloads-selection-operation = { $action } · Requête { $request }

downloads-selection-scope = { $count ->
    [one] { $count } téléchargement marqué
   *[other] { $count } téléchargements marqués
    }

downloads-selection-target = { $id } · Révision { $revision }

downloads-selection-accepted = { $target } · Accepté : { $state }, révision { $revision }

downloads-selection-invalid = [{ $code }] Sélectionnez de 1 à 32 UUID distincts, chacun avec sa révision positive observée.

downloads-selection-full = [{ $code }] Les 32 places sont occupées. Démarquez un téléchargement avant d’en marquer un autre.

downloads-selection-duplicate = [{ $code }] Un UUID apparaît deux fois. Utilisez chaque UUID une seule fois.

downloads-selection-uncertain-error = [{ $code }] Résultat non confirmé. Examinez cet UUID avant toute autre action.

downloads-selection-not-attempted = [{ $code }] Aucune action sur ce téléchargement car un résultat précédent reste non confirmé.

downloads-selection-tui-hint = Espace Marquer   M Vérifier

downloads-selection-tui-review-keys = Gauche/Droite Action   Haut/Bas Faire défiler   Entrée Vérifier   X Effacer   Échap Retour

downloads-selection-tui-confirm-keys = Y Appliquer   Échap Retour

downloads-selection-tui-read-keys = Haut/Bas Faire défiler   X Effacer   Échap Retour

downloads-selection-tui-pending-keys = Haut/Bas Faire défiler   Échap Retour

downloads-selection-tui-offline = Rétablissez la connexion et attendez la récupération du profil avant d’envoyer.

downloads-selection-tui-empty = Aucun téléchargement marqué. Revenez en arrière et appuyez sur Espace sur chaque ligne à marquer.

downloads-selection-cli-help = Vérifier une commande visant des révisions précises. Rien n’est envoyé sans --apply.

downloads-selection-cli-targets = De 1 à 32 entrées UUID@REV distinctes, dans l’ordre de traitement.

downloads-selection-cli-apply = Envoyer une seule fois les révisions vérifiées, à l’identique. Certaines lignes peuvent échouer.

downloads-selection-cli-preview = Vérification locale. Pour envoyer, répétez ces arguments à l’identique avec --apply.

downloads-gui-start-title = Votre premier téléchargement

downloads-gui-start-caption = Déposez un lien ici ou collez une URL pour commencer.

downloads-gui-paste = Coller un lien

downloads-gui-keys = Raccourcis clavier

downloads-gui-active = En cours

downloads-gui-activity = Activité

downloads-gui-files = Fichiers

downloads-gui-origins = Sources

downloads-gui-job-options = Options

downloads-gui-all-actions = Rechercher une action

downloads-gui-clear-search = Effacer les filtres

downloads-gui-global-speed = Débit total

downloads-gui-protocols = Autres protocoles

downloads-gui-close-notice = Les transferts continuent après la fermeture de cette fenêtre.
