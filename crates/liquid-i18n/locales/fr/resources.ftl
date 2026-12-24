## Resources. Missing translations use the English catalog.

resources-common-conflict = Un autre client a modifié les ressources. Comparez les valeurs actuelles et actualisez la révision avant d’enregistrer. Votre brouillon est conservé. Code : { $code }

resources-common-invalid-limits = Indiquez de 1 à 64 tâches, flux ou processus d’écriture par volume, et un débit maximal de 1 Tio/s ou aucun plafond propre. Corrigez les champs avant d’enregistrer. Code : { $code }

resources-common-invalid-quotas = Chaque quota logique doit être compris entre 65 536 octets et 1 Tio. Sa réduction préserve les réservations et les fichiers existants. Code : { $code }

resources-common-quota-exceeded = Un quota logique bloque cette opération. Vérifiez l’utilisation et les réservations. Augmentez le quota ou retirez explicitement des enregistrements en conservant leurs fichiers. Code : { $code }

resources-common-revision = Révision : { $value }

resources-common-active = Tâches actives : { $value }

resources-common-global-streams = Flux au total : { $value }

resources-common-host-streams = Flux par hôte : { $value }

resources-common-writers = Processus d’écriture par volume : { $value }

resources-common-global-rate = Débit global : { $value }

resources-common-host-rate = Débit par hôte : { $value }

resources-common-quota-revision = Révision des quotas : { $value }

resources-common-job-json = JSON des tâches : { $value } o

resources-common-metadata = Métadonnées : { $value } o

resources-common-ledger = Journal de reprise : { $value } o

resources-common-events = Événements : { $value } o

resources-home-title = Paramètres du profil

resources-home-scope = Paramètres communs au bureau et au terminal. La navigation conserve les brouillons. Les modifications prennent effet à l’enregistrement.

resources-home-draft = Brouillon enregistré : { $name }

resources-home-resume = Reprendre la modification

resources-home-discard = Abandonner cette modification locale

resources-home-transfer = Transfert

resources-home-defaults = Valeurs globales r{ $revision } · { $mode } · Plafond de { $streams } flux

resources-home-transfer-scope = Politique et dossier des nouveaux téléchargements. Les téléchargements et lots déjà acceptés gardent leurs options.

resources-home-edit-defaults = Modifier les valeurs globales par défaut

resources-home-profiles = Profils de transfert

resources-home-profiles-summary = Profils enregistrés : { $count }. Les files peuvent réutiliser ces réglages et en hériter champ par champ.

resources-home-manage-profiles = Gérer les profils

resources-home-resources = Ressources

resources-home-limits = Limites r{ $revision } · { $jobs } tâches actives · { $streams } flux au total · { $writers } processus d’écriture par volume

resources-home-resources-scope = Limites de tâches, de flux, de processus d’écriture et de débit. Consultation de l’utilisation logique du stockage. Si vous réduisez le plafond des tâches actives, les téléchargements en cours continuent et les suivants attendent.

resources-home-open-resources = Voir les ressources partagées

resources-tui-options-per-field = Options par champ

resources-tui-profile-limits = Limites du profil

resources-tui-mirrors = Miroirs

resources-tui-transfer-policy = Politique de transfert

resources-tui-mode-keep-inherit-value = Mode : keep/inherit/valeur

resources-tui-streams-keep-inherit-1-64 = Flux : keep, inherit ou 1 à 64

resources-tui-rate-keep-inherit-0 = Débit : keep, inherit ou valeur à partir de 0

resources-tui-mode-inherit-value = Mode : inherit/valeur

resources-tui-streams-inherit-1-64 = Flux : inherit ou 1 à 64

resources-tui-rate-inherit-0 = Débit : inherit ou valeur à partir de 0

resources-tui-empty = vide

resources-tui-supplied = fourni

resources-tui-waiting-for-confirmation = En attente de confirmation…

resources-tui-prepare-ctrl-g-previews = [ Préparer, Ctrl+G pour l’aperçu ]

resources-tui-apply-list-empty-clears = [ Appliquer la liste, laisser vide pour l’effacer ]

resources-tui-apply = [ Appliquer ]

resources-tui-refresh-revision-keep-fields = [ Actualiser la révision en conservant les champs ]

resources-tui-discard-edits-reload-observed = [ Abandonner les modifications et recharger les valeurs observées ]

resources-tui-up-down-tab-choose-enter-open = Haut/Bas/Tab Choisir  Entrée Ouvrir

resources-tui-transfer-defaults = Valeurs par défaut des transferts

resources-tui-new-downloads-accepted-jobs-keep-their-options = Nouveaux téléchargements. Les tâches acceptées gardent leurs options.

resources-tui-transfer-profiles = Profils de transfert

resources-tui-reusable-recipes-selected-by-queues = Réglages réutilisables sélectionnés par les files.

resources-tui-resources = Ressources

resources-tui-shared-limits-and-observed-logical-usage = Limites partagées et utilisation logique observée.

resources-tui-shared-daemon-settings = Paramètres partagés du démon

resources-tui-individual-metadata-limits = Limites individuelles des métadonnées

resources-tui-incompatible-limits-use-the-same-version = Limites incompatibles. Utilisez la même version.

resources-tui-per-item-technical-limits-read-only-here = Limites techniques par élément, en lecture seule ici.

resources-tui-global-byte-quotas-and-reservations-apply-per = Les quotas globaux en octets et les réservations s’appliquent par catégorie, indépendamment de ces limites.

resources-tui-storage-quotas = Quotas de stockage

resources-tui-quota-revision = Révision des quotas

resources-tui-over-quota = | QUOTA DÉPASSÉ

resources-tui-used-reserved-committed-quota-in-logical-bytes = Utilisé + réservé = engagé / quota, en octets logiques.

resources-tui-lowering-quotas-preserves-reservations-and-active-downloads = Réduire les quotas préserve les réservations et les téléchargements en cours. De nouvelles admissions ou augmentations peuvent attendre ou être refusées.

resources-tui-new-acceptance-pre-reserves-up-to-540672 = Chaque admission réserve à l’avance jusqu’à 540 672 o de JSON et 65 536 o de métadonnées. Un petit quota peut la bloquer.

resources-tui-events-are-pruned-by-bytes-and-a = Les événements sont purgés selon leur taille et une fenêtre de 1 024 événements, sans réservation persistante.

resources-tui-retire-records-to-free-metadata-or-raise = Retirez des enregistrements pour libérer des métadonnées ou augmentez le quota. Liquid ne supprime pas automatiquement les fichiers.

resources-tui-observed-logical-use = Utilisation logique observée

resources-tui-current-observation = État observé actuel

resources-tui-last-observation-refresh = Dernière observation, actualisation requise

resources-tui-no-observation-connect-to-the-daemon = Aucune observation. Connectez-vous au démon.

resources-tui-invalid-counters-refresh-the-connection = Compteurs invalides. Actualisez la connexion.

resources-tui-accounting-revision = Révision du décompte

resources-tui-other-metadata = Autres métadonnées

resources-tui-retained-jobs = Tâches conservées

resources-tui-anchors = Ancrages

resources-tui-accepted-requests = Requêtes acceptées

resources-tui-retired-jobs = Tâches retirées

resources-tui-ledger-blocks = Blocs du journal de reprise

resources-tui-ledger-generations = Générations du journal de reprise

resources-tui-event-count = Nombre d’événements

resources-tui-text-utf-8-integer-8-logical-b = TEXT : UTF-8. INTEGER : 8 octets logiques.

resources-tui-observed-logical-counts-quotas-and-reservations-are = Utilisation logique observée. Les quotas et les réservations sont appliqués par catégorie.

resources-tui-not-disk-size-db-wal-indexes-backups = Hors taille physique, base de données/WAL, index, sauvegardes et RSS.

resources-tui-downloaded-file-payload-bytes-are-outside-these = Les octets de contenu des fichiers téléchargés sont exclus de ces décomptes.

resources-tui-revision-refreshed-four-fields-kept = Révision actualisée, quatre champs conservés.

resources-tui-wait-for-resource-confirmation-fields-are-kept = Attendez la confirmation des ressources. Les champs sont conservés.

resources-tui-refresh-the-daemon-observation-before-applying = Actualisez les données du démon avant d’appliquer.

resources-tui-quotas-changed-compare-and-refresh-the-revision = Les quotas ont changé. Comparez les valeurs et actualisez la révision. Le brouillon est conservé.

resources-tui-use-whole-bytes-from-65536-to-1099511627776 = Indiquez un nombre entier de 65 536 à 1 099 511 627 776 octets par catégorie.

resources-tui-refresh-revision = [ Actualiser la révision ]

resources-tui-discard-edit = [ Abandonner la modification ]

resources-tui-compare-baseline-current-edited = [ Comparer les valeurs initiales, actuelles et modifiées ]

resources-tui-lowering-preserves-credit-no-file-deletion = La réduction conserve les réservations et les fichiers.

resources-tui-events-b = Événements (o)

resources-tui-field-mode = Mode

resources-tui-field-stream-ceiling = Plafond de flux

resources-tui-field-bytes-per-second = Octets/s (0 : illimité)

resources-tui-field-link-1 = Lien 1

resources-tui-field-link-2 = Lien 2

resources-tui-field-link-3 = Lien 3

resources-tui-field-link-4 = Lien 4

resources-tui-field-active-jobs = Tâches actives

resources-tui-field-global-streams = Flux au total

resources-tui-field-host-streams = Flux par hôte

resources-tui-field-volume-writers = Processus d’écriture par volume

resources-tui-field-global-rate = Octets/s au total (0 : illimité)

resources-tui-field-host-rate = Octets/s par hôte (0 : illimité)

resources-tui-field-value = { $label }: { $value }

resources-tui-current-value = Valeur actuelle : { $value }

resources-tui-edited-value = Valeur modifiée : { $value }

resources-tui-labelled-value = { $label }: { $value }

resources-tui-na = S. O.

resources-tui-bytes = { $value } B

resources-tui-count-limit = { $label }: { $count } / { $limit }

resources-tui-metadata-http-url = URL HTTP

resources-tui-metadata-strong-etag = ETag fort

resources-tui-metadata-execution-base = JSON de base d’exécution

resources-tui-metadata-legacy-record = Ancien enregistrement privé

resources-tui-metadata-transition-growth = Croissance par transition

resources-tui-metadata-private-page = Page privée

resources-tui-metadata-public-job = DTO de tâche public

resources-tui-metadata-diagnostic-text = Texte de diagnostic

resources-tui-metadata-diagnostic-code = Code de diagnostic

resources-tui-metadata-metric-reason = Motif de la mesure

resources-tui-pool-job-json = JSON des tâches

resources-tui-pool-metadata = Métadonnées

resources-tui-pool-ledger = Journal de reprise

resources-tui-pool-events = Événements

resources-tui-pool-commitment = { $label }: { $used } + { $reserved } = { $committed } / { $quota } B { $over }

resources-tui-active-reservations-count = Réservations actives : { $active } · Admissions en attente : { $pending }

resources-tui-legacy-reservations-count = Anciennes transitions : { $transitions } · Réservations d’intentions anciennes : { $intents }

resources-tui-quota-caption = Quotas, brouillon r{ $revision } / { $observed }
    F2 Utilisation | F3 Limites

resources-tui-quota-baseline-current = Valeur initiale : { $base } | Valeur actuelle : { $current }

resources-tui-quota-job-json = JSON des tâches (o)

resources-tui-quota-metadata = Métadonnées (o)

resources-tui-quota-ledger = Journal de reprise (o)

resources-tui-quotas-saved = Quotas de stockage enregistrés.

resources-tui-unexpected-quota-ack = Confirmation de quotas inattendue. Actualisez la révision et vérifiez les valeurs avant de réappliquer. Le brouillon est conservé.

resources-gui-accepted-requests-2 = Requêtes acceptées

resources-gui-active-jobs-1-64 = Tâches actives (1–64)

resources-gui-apply-quotas = Appliquer les quotas

resources-gui-back-keep-draft = Revenir en conservant le brouillon

resources-gui-back-keep-drafts = Revenir en conservant les brouillons

resources-gui-ctrl-enter-applies-quotas-tab-moves-through-four-fields = Ctrl+Entrée applique les quotas. Tab parcourt les quatre champs, la comparaison et les actions. Échap conserve les deux brouillons.

resources-gui-ctrl-enter-saves-resources-tab-moves-through-the-six = Ctrl+Entrée enregistre les ressources. Tab parcourt les six champs et les actions. Échap conserve le brouillon.

resources-gui-diagnostic-code = Code de diagnostic

resources-gui-diagnostic-text = Texte de diagnostic

resources-gui-discard-edit = Abandonner la modification

resources-gui-discard-edit-load-current-values = Abandonner la modification et charger les valeurs actuelles

resources-gui-download-limits = Limites de téléchargement

resources-gui-edit-discarded-all-six-fields-now-show-the-current = Modification abandonnée. Les six champs affichent les limites actuelles. Aucun changement n’a été appliqué.

resources-gui-events-b = Événements (o)

resources-gui-execution-base-json = JSON de base d’exécution

resources-gui-four-logical-byte-quotas-from-65536-b-to-1 = Quatre quotas logiques, de 65 536 o à 1 Tio. Les réduire préserve les réservations et les téléchargements en cours. Une nouvelle admission ou augmentation peut alors attendre ou être refusée. Retirer des enregistrements libère leurs métadonnées en conservant les fichiers. Une admission réserve à l’avance jusqu’à 540 672 o de JSON et 65 536 o de métadonnées. Un petit quota peut la bloquer. Les événements sont purgés selon leur taille et une fenêtre de 1 024 événements, sans réservation persistante. Ces quotas ne mesurent ni l’espace libre physique ni la mémoire résidente (RSS).

resources-gui-global-speed-bytes-s-empty-or-0-for-no = Débit global (octets/s, vide ou 0 pour illimité)

resources-gui-global-streams-1-64 = Flux au total (1–64)

resources-gui-http-url = URL HTTP

resources-gui-individual-metadata-limits = Limites individuelles des métadonnées

resources-gui-job-anchors-2 = Ancrages de tâches

resources-gui-job-and-anchor-json = JSON des tâches et des ancrages

resources-gui-ledger-blocks = Blocs du journal de reprise

resources-gui-ledger-generations = Générations du journal de reprise

resources-gui-legacy-private-record = Ancien enregistrement privé

resources-gui-limits-changed-in-another-client-compare-current-values-and = Un autre client a modifié les limites. Comparez les valeurs actuelles et actualisez la révision. Votre brouillon est conservé.

resources-gui-limits-saved-for-all-downloads-in-this-profile = Limites enregistrées pour tous les téléchargements de ce profil.

resources-gui-live-limits-for-all-downloads-in-this-profile-when = Limites en vigueur pour tous les téléchargements de ce profil. Réduire le nombre de tâches actives laisse les téléchargements en cours continuer et fait attendre les suivants. Le débit compte les octets des fichiers, hors TLS/TCP.

resources-gui-logical-profile-bytes-text-counts-its-original-utf-8 = Octets logiques du profil : TEXT compte les octets UTF-8 d’origine et chaque INTEGER non nul occupe 8 octets. Le JSON inclut les ancrages retirés et le journal de reprise les anciennes générations conservées. Le total exclut l’espace physique SQLite, les index, le WAL, les sauvegardes, les fichiers téléchargés et la mémoire résidente (RSS). Les quotas logiques et les réservations s’appliquent par catégorie. Voir Quotas de stockage.

resources-gui-logical-profile-storage-usage = Utilisation logique du stockage du profil

resources-gui-logical-total = Total logique

resources-gui-metric-reason = Motif de la mesure

resources-gui-n-a = S. O.

resources-gui-no-daemon-observation-yet-connect-the-profile-to-read = Aucune observation du démon. Connectez le profil pour consulter son utilisation du stockage.

resources-gui-no-own-cap = aucun plafond propre

resources-gui-no-valid-storage-observation-yet-the-daemon-will-be = Aucune observation valide du stockage. Le démon sera interrogé à nouveau.

resources-gui-other-metadata = Autres métadonnées

resources-gui-private-page = Page privée

resources-gui-public-job-dto = DTO de tâche public

resources-gui-quotas-changed-in-another-client-compare-current-values-and = Les quotas ont changé dans un autre client. Comparez les valeurs et actualisez la révision. Les champs sont conservés.

resources-gui-read-only-individual-technical-limits-for-this-version-these = Limites techniques individuelles en lecture seule pour cette version. Elles sont distinctes des quotas globaux des quatre catégories de stockage. Consultez ou modifiez les quotas globaux et les réservations sous Quotas de stockage.

resources-gui-reconnected-inspect-current-quotas-and-refresh-revision-before-retrying = Connexion rétablie. Consultez les quotas actuels et actualisez la révision avant de réessayer. Les champs sont conservés.

resources-gui-reconnected-review-current-values-and-refresh-the-revision-before = Connexion rétablie. Vérifiez les valeurs actuelles et actualisez la révision avant d’enregistrer de nouveau. Les champs sont conservés.

resources-gui-refresh-revision-keep-fields = Actualiser la révision en conservant les champs

resources-gui-resources = Ressources

resources-gui-resume-ledger = Journal de reprise

resources-gui-retained-events = Événements conservés

resources-gui-retained-records-2 = Enregistrements conservés

resources-gui-retired-records = Enregistrements retirés

resources-gui-revision-refreshed-edited-fields-are-kept-no-changes-were = Révision actualisée. Les champs modifiés sont conservés. Aucun changement n’a été appliqué. Vérifiez les valeurs puis enregistrez-les.

resources-gui-revision-refreshed-four-fields-are-kept = Révision actualisée. Les quatre champs sont conservés.

resources-gui-shared-resources = Ressources partagées

resources-gui-speed-per-host-bytes-s-empty-or-0-for = Débit par hôte (octets/s, vide ou 0 pour illimité)

resources-gui-storage-observation-is-inconsistent-values-are-unavailable-reconnect-the = Les données de stockage sont incohérentes. Les valeurs sont indisponibles. Reconnectez le profil pour les lire à nouveau.

resources-gui-storage-quotas = Quotas de stockage

resources-gui-storage-quotas-saved-for-this-profile = Quotas de stockage enregistrés pour ce profil.

resources-gui-storage-usage = Utilisation du stockage

resources-gui-storage-usage-is-read-only-tab-moves-through-panes = L’utilisation du stockage est en lecture seule. Tab parcourt les volets et le bouton Retour. Échap conserve le brouillon des limites.

resources-gui-streams-per-host-1-64 = Flux par hôte (1–64)

resources-gui-the-revision-changed-fields-are-kept-refreshing-the-revision = La révision a changé. Les champs sont conservés. Actualiser la révision n’applique pas le brouillon.

resources-gui-transition-growth = Croissance par transition

resources-gui-use-whole-bytes-from-65536-to-1099511627776-per-pool = Indiquez un nombre entier de 65 536 à 1 099 511 627 776 octets par catégorie.

resources-gui-used-reserved-committed-quota-logical-bytes = Utilisé + réservé = engagé / quota (octets logiques)

resources-gui-view-download-limits-keep-fields = Voir les limites de téléchargement en conservant les champs

resources-gui-view-logical-storage-usage-keep-fields = Voir l’utilisation logique du stockage en conservant les champs

resources-gui-view-storage-quotas-keep-both-drafts = Voir les quotas de stockage en conservant les deux brouillons

resources-gui-waiting-for-resource-confirmation-you-can-view-the-panes = En attente de la confirmation des ressources. Vous pouvez consulter les volets. Les deux brouillons sont conservés.

resources-gui-writers-per-volume-1-64 = Processus d’écriture par volume (1–64)

resources-gui-byte-value = { $value } o

resources-gui-commitment = { $used } + { $reserved } = { $committed } / { $quota } B

resources-gui-commitment-over = { $used } + { $reserved } = { $committed } / { $quota } o · QUOTA DÉPASSÉ

resources-gui-count-capacity = Limites actuelles : { $records } enregistrements conservés · { $anchors } ancrages de tâches · { $requests } requêtes acceptées. Les ancrages incluent les enregistrements retirés. Le bureau et le terminal partagent ces limites par profil.

resources-gui-count-value = { $value } / { $maximum }

resources-gui-current-limits = Valeurs actuelles r{ $revision } : { $summary }

resources-gui-draft-revision-value = Révision du brouillon r{ $revision }

resources-gui-invalid-limits-help = Indiquez des entiers : de 1 à 64 tâches, flux ou processus d’écriture par volume et un débit en octets/s d’au plus 1 Tio/s. Laissez vide ou indiquez 0 pour supprimer une limite de débit.

resources-gui-job-json = JSON des tâches

resources-gui-job-json-bytes = JSON des tâches (o)

resources-gui-labelled-value = { $label }: { $value }

resources-gui-last-limits = Dernières limites connues r{ $revision } : { $summary }

resources-gui-ledger-bytes = Journal de reprise (o)

resources-gui-limits-reply-mismatch = La réponse ne correspond pas à la révision et aux six valeurs envoyées. L’application n’a pas été confirmée. Vérifiez les valeurs actuelles et conservez le brouillon.

resources-gui-limits-summary = Tâches actives : { $active } · Flux globaux : { $global } · Flux/hôte : { $host } · Écritures/volume : { $writers } · Débit global (o/s) : { $global-rate } · Débit/hôte (o/s) : { $host-rate }

resources-gui-metadata-bytes = Métadonnées (o)

resources-gui-observation-failed = Impossible d’actualiser l’état du démon : { $error }. La dernière observation est conservée et sera redemandée. Le brouillon des limites est conservé.

resources-gui-quota-comparison = Valeur initiale : { $baseline } · Valeur actuelle : { $current }

resources-gui-quota-reply-mismatch = La réponse ne correspond pas à la révision et aux quatre quotas envoyés. L’application n’a pas été confirmée. Vérifiez les quotas actuels et conservez le brouillon.

resources-gui-quota-revisions = Brouillon des quotas r{ $draft } · Révision observée { $current }

resources-gui-reservation-counts = Réservations actives : { $active } · Admissions en attente : { $pending } · Anciennes transitions : { $transitions } · Réservations d’intentions anciennes : { $intents }

resources-gui-revision-value = r{ $revision }

resources-gui-save-resources = Enregistrer les ressources

resources-gui-storage-status-current = État du stockage r{ $revision } · Actualisé avec l’état du démon.

resources-gui-storage-status-offline = État du stockage r{ $revision } · Hors ligne. La dernière observation peut être obsolète.

resources-gui-storage-status-stale = État du stockage r{ $revision } · État actuel indisponible. La dernière observation peut être obsolète.

resources-gui-strong-etag = ETag fort

resources-gui-waiting-for-confirmation = En attente de confirmation…

resources-home-observation-current = État actuel observé par le démon. Les résumés ci-dessous correspondent à cette même observation.

resources-home-observation-last-known = Dernière observation valide connue. Elle n’a pas été actualisée et peut être obsolète. Les brouillons sont conservés.

resources-home-observation-unavailable = Aucune observation valide du démon. Connectez le profil pour consulter le résumé de ses paramètres.

resources-home-observation-value-unavailable = Aucune observation valide

pc-gui-group = Contrôler tous les téléchargements de ce profil

pc-gui-schedule-review = La planification doit être vérifiée. Les nouveaux départs sont bloqués. Vérifiez ou désactivez la planification. Les tâches actives gardent leur état.

pc-gui-review-schedule = Vérifier la planification

pc-gui-pause-label = Suspendre ce profil et attendre les écritures en cours

pc-gui-continue-label = Reprendre uniquement les tâches suspendues par ce profil

pc-gui-refresh = Actualiser l’état

pc-gui-scope = Portée

pc-gui-scope-detail = La suspension bloque les nouveaux départs et attend que les tâches actives aient terminé les écritures en cours. La reprise préserve les tâches enregistrées en file et les pauses individuelles. Les téléchargements sans reprise sûre ne redémarrent pas.

pc-gui-unknown-guidance = Actualisez pour vérifier la même demande. Abandonner le suivi n’annule pas l’opération du démon.

pc-gui-discard = Abandonner le suivi

pc-gui-unobserved = Profil : en attente d’observation

pc-gui-profile-state = Profil : { $phase }

pc-gui-last-known = { $status } · Dernier état connu

pc-gui-receipt = { $action } : { $phase } · Requête { $request } · Révision attendue { $revision }

pc-gui-cohort = Révision { $revision } · Incluses { $included } · En attente { $pending } · Suspendues { $paused } · Ignorées { $skipped } · Reprises { $continued }

appearance-title = Apparence
appearance-compact = Liste compacte
appearance-confirm-exit = Demander confirmation si des transferts sont en cours
appearance-on = Oui
appearance-off = Non
appearance-saving = Enregistrement…
appearance-failed = Échec de l’enregistrement. Vérifiez la connexion au service et réessayez.
appearance-close-remember = Mémoriser et fermer
appearance-close-title = Fermer Liquid ?
appearance-close-info = Les transferts continueront en arrière-plan. Rouvrez ce profil pour les consulter.
appearance-close-now = Fermer le client
appearance-stay = Retour
appearance-hint = Ces réglages sont communs à l’application de bureau et au terminal de ce profil.

activity-title = Transferts en cours
activity-open = Ouvrez une catégorie pour consulter ses tâches.
activity-tools = F10 ouvre les outils
activity-count = { $group } · { $count }
activity-recent = Transferts récents
activity-history-error = Historique en partie indisponible.
activity-all = Tout afficher
activity-technical = Détails techniques
activity-selected-files = Fichiers sélectionnés
