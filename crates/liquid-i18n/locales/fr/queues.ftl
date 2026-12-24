## Queues. Missing translations use the English catalog.

queues-common-conflict = Les données ont changé depuis la sélection. Actualisez la révision ou l’aperçu en conservant le brouillon, puis confirmez à nouveau. ({ $code })

queues-common-unavailable = La file n’est plus disponible. Actualisez la liste et choisissez-en une autre. Les tâches et les fichiers sont conservés. ({ $code })

queues-common-protected = La file General ne peut pas être supprimée. Vous pouvez la modifier ou créer une autre file. ({ $code })

queues-common-in-use = Des tâches ou des lignes en attente utilisent cette file. Déplacez-les ou changez la file des lots en attente avant le retrait. Les fichiers sont conservés. ({ $code })

queues-common-capacity = La limite de 32 files actives est atteinte. Retirez une file inutilisée. La file General est conservée. ({ $code })

queues-common-history-capacity = La limite de 4 096 intentions de file conservées est atteinte. Utilisez un autre profil. Les clés antérieures sont conservées. ({ $code })

queues-common-invalid = Vérifiez le nom (1 à 128 octets), le plafond (1 à 64 tâches) et le chemin absolu du dossier. ({ $code })

queues-common-directory = Vérifiez le dossier de destination ou sa source d’héritage avant d’accepter. ({ $code })

queues-common-intention-conflict = Cette clé correspond à d’autres paramètres. Examinez l’intention précédente ou préparez explicitement une nouvelle demande. ({ $code })

queues-common-ambiguous = Les options sont personnalisées à la fois en bloc et par champ. Utilisez une seule de ces représentations. ({ $code })

queues-common-public-diagnostic = { $guidance }
    Message public : { $message }
    Action de récupération : { $action }
    { $notice }

queues-common-summary = { $id } r{ $revision } { $name } · { $active }/{ $limit } actives · { $waiting } en attente · { $held } retenues · { $aggregate }

queues-common-heading = { $id } r{ $revision } { $name }

queues-common-admission = Priorité d’admission : { $priority } · Maximum de tâches actives : { $limit }

queues-common-directory-intent = Dossier configuré pour les nouvelles admissions : { $directory }

queues-common-profile = Profil de transfert de base : { $profile }

queues-common-global-base = Global

queues-common-inherit = Valeur héritée. Consultez l’aperçu des valeurs effectives.

queues-common-policy-intent = Réglages par tâche : { $mode } / { $streams } flux / { $rate }

queues-common-consequences = La priorité et le plafond de tâches actives régissent l’admission. Le débit configuré par tâche s’applique à chacune. Les téléchargements HTTP de la file, y compris ceux en cours, se partagent son plafond. Modifier ce plafond conserve leurs réglages individuels.

queues-cli-input = { $message } ({ $code })

queues-cli-input-action = Vérifiez les arguments et réessayez.

queues-cli-invalid-directory = Dossier invalide.

queues-cli-unavailable = File indisponible.

queues-cli-effective = Politique effective pour les nouvelles admissions : { $mode } / { $streams } flux / { $rate }

queues-cli-removed = File retirée, tâches et fichiers conservés : { $id }

queues-cli-help-about = Files de ce profil. Tous les clients utilisent le même démon.

queues-cli-help-list = Afficher les files et les nombres de tâches observés.

queues-cli-help-inspect = Examiner les options configurées et effectives sans les modifier.

queues-cli-help-create = Créer une file avec une demande pouvant être répétée, sans lancer de tâche.

queues-cli-help-edit = Modifier la configuration en indiquant explicitement la révision.

queues-cli-help-remove = Retirer une file sans tâche ni ligne en attente en conservant les fichiers.

queues-cli-help-assign = Changer la file ou la priorité d’une tâche arrêtée en conservant sa destination.

queues-cli-help-id = UUID canonique de la tâche ou de la file indiquée.

queues-cli-help-name = Nom de la file, de 1 à 128 octets en UTF-8.

queues-cli-help-revision = Révision observée de la file ou de la tâche. Le brouillon est conservé en cas de conflit.

queues-cli-help-queue-revision = Révision observée de la file de destination.

queues-cli-help-priority = Priorité d’admission : low, normal ou high. Elle n’attribue pas de bande passante.

queues-cli-help-active = Plafond de 1 à 64 tâches actives. Les tâches déjà admises continuent.

queues-cli-help-directory = Dossier pour les nouvelles admissions. Les fichiers déjà acceptés restent à leur emplacement.

queues-cli-help-profile = UUID du profil de transfert servant de base.

queues-cli-help-key = UUID de la demande de création. Conservez les paramètres si vous la répétez.

queues-cli-help-no-directory = Spécifier explicitement qu’aucun dossier n’est utilisé ni hérité.

queues-cli-help-inherit-directory = Hériter à nouveau du dossier de base.

queues-cli-help-global = Dissocier le profil et utiliser la configuration globale.

queues-cli-help-inherit-policy = Hériter des champs de politique. Une affectation réapplique la politique en conservant la destination.

queues-cli-help-mode = Mode canonique auto, sequential ou manual. Ces valeurs sont transmises telles quelles.

queues-cli-help-streams = Plafond de 1 à 64 flux par tâche. Le mode auto mesure la concurrence utile.

queues-cli-help-rate = Octets/s par tâche. 0 désactive le plafond propre à la tâche. Les limites supérieures restent applicables.

queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept = La file et la priorité ont été appliquées à la tâche. Sa destination est conservée.

queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie = L’état actuel a été consulté. La demande initiale reste non confirmée. Vérifiez la file et la priorité avant de réappliquer.

queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin = Connexion rétablie, sélection conservée. Examinez l’état actuel de la tâche avant de réappliquer. La demande initiale reste non confirmée.

queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to = Connexion rétablie, brouillon conservé. Vérifiez la file et enregistrez à nouveau pour rapprocher les états.

queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before = La révision de l’UUID a été consultée. La file et la priorité sélectionnées sont conservées. Vérifiez-les avant d’appliquer.

queues-gui-the-job-changed-after-the-read-or-is-still-active-selection = La tâche a changé depuis la lecture ou est encore active. La sélection est conservée. Actualisez cet UUID une fois la tâche stable avant d’appliquer.

queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept = Cet UUID a été retiré. La sélection est conservée, mais aucune tâche exécutable ne peut la recevoir.

queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again = La lecture a pris fin sans réponse confirmée. Actualisez de nouveau cet UUID. La file et la priorité sont conservées. Aucun changement n’a été appliqué.

queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an = L’aperçu ne contient aucun dossier. Choisissez une destination personnalisée ou configurez un dossier pouvant être hérité.

queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft = L’aperçu ne correspond pas à cette sélection. Demandez-le à nouveau. Le brouillon est conservé.

queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy = File enregistrée. Les tâches existantes conservent leur destination et leurs paramètres appliqués.

queues-gui-queue-removed-no-files-were-deleted = File retirée. Tous les fichiers ont été conservés.

queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to = Indiquez un nom de 1 à 128 octets, un dossier absolu d’au plus 4 096 octets et une limite de 1 à 64 tâches actives. Pour les réglages personnalisés, choisissez de 1 à 64 flux et un nombre entier d’octets par seconde.

queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was = La file n’est plus disponible. Les champs sont conservés. Aucune modification n’a été appliquée.

queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri = Révision et base actualisées. Le nom, la priorité, le plafond, les réglages et les valeurs personnalisées sont conservés. Enregistrer les appliquera à la révision actuelle.

queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept = Lecture de la révision de cet UUID. La file et la priorité sont conservées.

queues-gui-edit-queue-and-inheritance = Modifier la file et les options héritées

queues-gui-name = Nom

queues-gui-active-job-ceiling-1-64 = Plafond de tâches actives (1–64)

queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree = La priorité et le plafond régissent les admissions ultérieures. Les tâches actives continuent. Le dossier et la politique s’appliquent aux futures admissions ou si vous les réappliquez explicitement.

queues-gui-reusable-transfer-profile = Profil de transfert réutilisable

queues-gui-no-recipe-global-base = Aucun réglage prédéfini, base globale

queues-gui-save-queue = Enregistrer la file

queues-gui-back = Retour

queues-gui-refresh-revision-and-base-keep-fields = Actualiser la révision et la base en conservant les champs

queues-gui-admission-priority = Priorité d’admission

queues-gui-queues = Files d’attente

queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture = Groupes de ce profil de démon. Le plafond global s’applique toujours. Les captures conservent leurs paramètres appliqués, même si la file est modifiée ultérieurement.

queues-gui-waiting-for-daemon-confirmation-draft-kept = En attente de confirmation du démon. Brouillon conservé.

queues-gui-remove-queue = Retirer la file

queues-gui-confirm-removal = Confirmer la suppression

queues-gui-queue-changed-review-it-again-before-removal = La file a changé. Vérifiez-la de nouveau avant de la retirer.

queues-gui-new-queue = Nouvelle file

queues-gui-back-to-links = Retour aux liens

queues-gui-back-to-downloads = Retour aux téléchargements

queues-gui-transfer-profiles = Profils de transfert…

queues-gui-no-own-cap-aggregate-ceilings-still-apply = Aucun plafond propre. Les plafonds partagés restent applicables.

queues-gui-no-default-directory = Aucun dossier par défaut

queues-gui-edit-queue = Modifier la file

queues-gui-apply-to-job = Appliquer à la tâche

queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before = La révision de la tâche a changé ou reste non confirmée. Actualisez cet UUID avant d’appliquer. La sélection est conservée.

queues-gui-refresh-job-revision-keep-selection = Actualiser la révision de la tâche en conservant la sélection

queues-gui-replace-directories-of-all-pending-entries = Remplacer les dossiers de TOUTES les entrées en attente

queues-gui-keep-every-pending-destination = Conserver toutes les destinations en attente

queues-gui-destination-inherit-queue-directory = Destination : hériter du dossier de la file

queues-gui-destination-custom-path = Destination : chemin personnalisé

queues-gui-review-selection-in-links = Vérifier la sélection dans Liens

queues-gui-use-when-adding = Utiliser lors de l’ajout

queues-gui-general-with-explicit-options = General avec des options explicites

queues-gui-row = { $name } · { $active } actives · { $waiting } en attente · { $held } retenues

queues-gui-details = { $name } r{ $revision } · plafond actif : { $active } · priorité de la file : { $priority }

queues-gui-effective-policy = { $origin } · { $mode } · { $streams } flux au maximum

queues-gui-rate = Débit effectif par tâche : { $rate }

queues-gui-directory-value = Dossier : { $directory }

queues-gui-remove-confirmation = Retirer la file « { $name } » r{ $revision }. Le retrait est possible uniquement si aucune tâche n’y fait référence. Les fichiers sont conservés.

queues-gui-assignment-scope = Appliquer à la tâche « { $name } ». Le plafond partagé de la nouvelle file s’appliquera au prochain transfert. Les réglages, leurs origines et la destination sont conservés.

queues-gui-observation-unavailable = Aucun état actuel des files. Les modifications locales sont conservées. Attendez une réponse valide du démon avant de les appliquer.

queues-gui-observation-last-known = Dernières files et derniers réglages connus. Les modifications locales sont conservées. Attendez une réponse actuelle du démon avant de les appliquer.

queues-tui-input-too-long-or-contains-controls = Saisie trop longue ou contenant des caractères de contrôle

queues-tui-revision-refreshed-visible-fields-are-kept-save = Révision actualisée, champs modifiés conservés. Vérifiez-les, puis enregistrez pour appliquer.

queues-tui-check-name-low-normal-high-priority-jobs1 = Vérifiez le nom, la priorité low/normal/high, le nombre de tâches actives (1–64), le dossier et les réglages inherit/custom avec un mode, un nombre de flux et un débit valides.

queues-tui-n-new-e-edit-v-sources-p = n Nouvelle  e Modifier  v Sources  p Profils
    x Retirer  Ctrl+D Valeurs par défaut  d Téléchargements

queues-tui-tab-fields-save-revision-enter-apply-esc = Tab Champs/Enregistrer/Révision  Entrée Appliquer
    Échap Retour  Ctrl+U Effacer

queues-tui-x-confirm-removal-esc-enter-back = x Confirmer le retrait  Échap/Entrée Retour

queues-tui-up-down-scroll-esc-back = Haut/Bas Faire défiler  Échap Retour

queues-tui-daemon-supplied-no-field-sources-refresh = Le démon n’a fourni aucune source pour les champs. Actualisez.

queues-tui-admission-priority-not-bandwidth = Priorité d’admission, sans attribution de bande passante.

queues-tui-waiting = en attente

queues-tui-waiting-for-daemon-queues = En attente des files du démon…

queues-tui-remove-configuration-only-reassign-jobs-first-if = Seule la configuration sera retirée. Réaffectez d’abord les tâches restantes. La file General est conservée.

queues-tui-profile-unavailable = Profil indisponible

queues-tui-selected-profile = Profil sélectionné

queues-tui-arrows-cycle-none-uses-global-defaults = Flèches pour parcourir. none utilise les valeurs globales par défaut.

queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new = Priorité/plafond : admissions futures.
    Dossier/politique : nouvelles acceptations.
    Les tâches actives continuent. inherit = réglages hérités.

queues-tui-waiting-for-confirmation = En attente de confirmation…

queues-tui-queue = File d’attente

queues-tui-unavailable = indisponible

queues-tui-priority = Priorité

queues-tui-policy = Politique

queues-tui-inherit-queue-values = Hériter des valeurs de la file

queues-tui-use-form-policy = Utiliser la politique du formulaire

queues-tui-keep-applied-policy = Conserver la politique appliquée

queues-tui-directories = Dossiers

queues-tui-replace-all-pending-directories = Remplacer TOUS les dossiers en attente

queues-tui-keep-every-pending-destination = Conserver toutes les destinations en attente

queues-tui-destination = Destination

queues-tui-field-name-in-inherited-directory = Champ = nom dans le dossier hérité

queues-tui-explicit-form-path = Chemin explicite du formulaire

queues-tui-destination-and-file-are-preserved = La destination et le fichier sont conservés

queues-tui-accept-preview = [ Accepter l’aperçu ]

queues-tui-apply = [ Appliquer ]

queues-tui-preview = [ Aperçu ]

queues-tui-refresh-revisions-keep-options = [ Actualiser les révisions et conserver les options ]

queues-tui-explicit-general-no-inheritance = [ General explicite, sans héritage ]

queues-tui-pending-options-confirm-afterward = Options en attente. Confirmez-les ensuite.

queues-tui-local-capture-choosing-queue-does-not-create = Capture locale. Le choix d’une file ne crée aucune tâche.

queues-tui-new-download-choosing-queue-does-not-add = Nouveau téléchargement. Le choix d’une file n’ajoute rien.

queues-tui-preview-to-see-resolved-values-and-sources = Affichez l’aperçu pour voir les valeurs effectives et leurs sources.

queues-tui-custom = Personnalisé

queues-tui-every-pending-destination-is-kept = Toutes les destinations en attente sont conservées

queues-tui-no-inheritable-directory = Aucun dossier à hériter

queues-tui-enter-accept-v-sources-per-field = Entrée Accepter  v Sources par champ

queues-tui-esc-then-o-preview-apply-reset = Échap puis O : aperçu Appliquer/Réinitialiser

queues-tui-arrows-space-changes-tab-selects-action = Flèches/Espace Modifier  Tab Choisir une action

queues-tui-confirmed = Reçu confirmé.

queues-tui-observation-required = Aucun état actuel valide. Conservez le brouillon et attendez la liste du démon avant d’actualiser la révision.

queues-tui-catalog-current = Liste actuelle du démon.

queues-tui-catalog-last-known = Dernière liste connue. Les révisions ne sont pas actualisées.

queues-tui-catalog-unavailable = Liste indisponible. Attendez la réponse du démon.

queues-tui-list-row = { $name }  { $active }/{ $limit }  { $waiting } en attente

queues-tui-global = Global

queues-tui-field-name = Nom

queues-tui-field-priority = Priorité low/normal/high

queues-tui-field-active = Tâches actives 1..64

queues-tui-field-directory = Dossier : inherit/none/chemin

queues-tui-field-policy = Politique inherit/custom

queues-tui-field-mode = Mode : inherit/auto/sequential/manual

queues-tui-field-streams = Flux : inherit ou 1 à 64

queues-tui-field-rate = Débit par tâche : inherit ou 0 = aucun plafond propre

queues-tui-field-profile = Profil none/UUID (flèches)

queues-tui-save = [ Enregistrer ]

queues-tui-refresh-revision = [ Actualiser la révision en conservant les champs ]

queues-tui-refresh-timeout = L’actualisation de l’enregistrement a expiré. Conservez la sélection et actualisez de nouveau cet UUID.

queues-tui-record-retired = Enregistrement retiré. Conservez la sélection modifiée et consultez le reçu dans la bibliothèque. L’affectation est désactivée.

queues-tui-refresh-mismatch = L’enregistrement actualisé ne correspond pas à l’UUID ou à la révision relevés. Conservez la sélection et actualisez à nouveau.

queues-tui-original-unproven = État actuel consulté. L’acceptation initiale n’est pas établie. Vérifiez avant de réappliquer.

queues-tui-preview-mismatch = L’identifiant de l’aperçu est inattendu. Actualisez et demandez un nouvel aperçu.

queues-tui-technical-error = L’opération a échoué. Conservez les modifications et examinez l’état avant de réessayer. Détail technique éventuellement abrégé : { $detail }

queues-tui-diagnostic-title = Diagnostic de l’opération, brouillon conservé

queues-tui-diagnostic-help = Haut/Bas Faire défiler  v/Échap/Entrée Revenir sans appliquer

queues-tui-diagnostic-open = v Lire le diagnostic complet et conserver les modifications

queues-common-aggregate = Débit partagé de la file : { $rate }

queues-common-no-queue-cap = Aucun plafond de file

queues-common-rate-entry-error = Plafond de file : saisissez un entier de 0 à 1099511627776 o/s. 0 supprime le plafond partagé.

queues-common-invalid-rate = Le débit partagé de la file est invalide. Saisissez de 1 à 1099511627776 o/s ou supprimez le plafond. ({ $code })

queues-common-rate-field = Plafond de file (o/s, 0 = aucun)

queues-common-rate-scope = Tous les téléchargements HTTP actifs de cette file se partagent le plafond. Les autres limites restent applicables.

queues-cli-help-aggregate-rate = Plafond partagé pour les données HTTP de cette file en octets/s. 0 le supprime. Il s’applique aux transferts en cours et futurs.
