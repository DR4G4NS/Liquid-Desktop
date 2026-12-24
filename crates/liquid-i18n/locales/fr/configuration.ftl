## Configuration. Missing translations use the English catalog.

configuration-common-conflict = La configuration a changé. Votre brouillon est conservé. Actualisez la révision et demandez un nouvel aperçu avant d’appliquer les modifications. Code : { $code }

configuration-common-preview-required = Demandez au démon un aperçu de cette même opération et examinez-le avant de l’appliquer. Code : { $code }

configuration-common-profile-unavailable = Le profil n’est plus disponible. Conservez votre brouillon et consultez les profils disponibles avant d’en choisir un autre. Code : { $code }

configuration-common-profile-in-use = Des files d’attente utilisent ce profil. Affectez-leur un autre profil de transfert avant de le supprimer. Code : { $code }

configuration-common-profile-capacity = La limite de profils ou d’historique est atteinte. Vérifiez les enregistrements conservés avant de lancer une nouvelle opération. Code : { $code }

configuration-common-invalid-profile = Utilisez un nom de 1 à 128 octets sans caractère de contrôle et des valeurs valides pour chaque champ. Code : { $code }

configuration-common-directory = Choisissez un dossier existant dont le chemin absolu tient dans 512 octets. Pour hériter de la destination, un dossier doit être défini dans la chaîne sélectionnée. Code : { $code }

configuration-common-no-parent = Les valeurs globales par défaut n’ont pas de niveau parent. Indiquez une valeur explicite. Les profils et les files d’attente peuvent en hériter. Code : { $code }

configuration-common-job-busy = Mettez la tâche en pause et attendez la fin des écritures en cours avant de modifier ses options. Code : { $code }

configuration-common-destination-started = Ce transfert a déjà une destination. Conservez-la ou créez une nouvelle demande pour télécharger vers un autre fichier. Code : { $code }

configuration-cli-directory = Dossier : { $value } ({ $origin })

configuration-cli-input = { $message } Vérifiez les arguments et réessayez. Code : { $code }

configuration-cli-invalid-directory = Dossier non valide

configuration-cli-invalid-destination = Destination non valide

configuration-cli-profile-unavailable = Profil de transfert indisponible

configuration-cli-no-parent = Les valeurs globales par défaut n’ont pas de niveau parent

configuration-gui-another-draft-is-kept-and-shown-with-its-name-and = Un autre brouillon est conservé. Son nom et son identifiant sont affichés. Enregistrez-le ou abandonnez-le avant d’ouvrir les profils.

configuration-gui-apply-mismatch = La réponse ne correspond pas à la tâche et à la révision visées. L’application des modifications reste à confirmer. Conservez le brouillon et vérifiez cet UUID.

configuration-gui-apply-this-preview = Appliquer cet aperçu

configuration-gui-back = Retour

configuration-gui-back-keep-edit = Revenir en conservant les modifications

configuration-gui-check-custom-fields-and-the-absolute-directory-inherit-differs-from = Vérifiez les champs personnalisés et le chemin absolu du dossier. Choisir « Hériter » reprend la valeur du parent. Vous pouvez aussi choisir explicitement de ne définir aucun plafond ou dossier propre.

configuration-gui-configuration-saved-options-already-applied-to-jobs-and-batches-are = Configuration enregistrée. Les tâches et lots existants conservent les options qui leur ont déjà été appliquées.

configuration-gui-confirm-removal = Confirmer la suppression

configuration-gui-continue-editing = Poursuivre la modification

configuration-gui-daemon-preview = Aperçu du démon

configuration-gui-discard-local-edit = Abandonner les modifications locales

configuration-gui-draft-changed-request-a-new-preview = Le brouillon a changé. Demandez un nouvel aperçu.

configuration-gui-draft-defaults = Valeurs globales par défaut des transferts r{ $revision }

configuration-gui-draft-profile = Profil de transfert « { $name } » · { $identity }

configuration-gui-edit-profile = Modifier le profil

configuration-gui-edit-transfer-profile = Modifier le profil de transfert

configuration-gui-effective-job-options = Options effectives de la tâche

configuration-gui-finish-the-current-form-or-go-back-before-opening-another = Terminez le formulaire actuel ou revenez en arrière avant d’ouvrir une autre configuration. Les valeurs du formulaire sont conservées.

configuration-gui-global-transfer-defaults = Valeurs globales par défaut des transferts

configuration-gui-invalid-options = Utilisez des nombres entiers : de 1 à 64 flux et un débit en octets/s allant jusqu’à 1 Tio/s. Un débit vide ou égal à 0 supprime le plafond propre. « Hériter » reprend la valeur du parent.

configuration-gui-job-changed-draft-kept-refresh-this-uuid-revision-before-applying = La tâche a changé. Le brouillon est conservé. Actualisez la révision de cet UUID avant d’appliquer les modifications.

configuration-gui-job-identity = { $name } · { $id } r{ $revision }

configuration-gui-keep = Conserver

configuration-gui-keep-preserves-value-and-origin-reset-takes-the-current-chain = « Conserver » garde la valeur et son origine. « Réinitialiser » reprend les valeurs héritées actuelles. « Personnaliser » crée une exception. Vérifiez l’aperçu du démon avant d’appliquer les modifications.

configuration-gui-new = nouveau

configuration-gui-new-profile = Nouveau profil

configuration-gui-no-own-cap = Aucun plafond propre

configuration-gui-options-applied-with-revision-and-provenance-execution-was-not-restart = Options appliquées avec leur révision et leur origine. L’exécution n’a pas été relancée.

configuration-gui-preview-effective-options = Aperçu des options effectives

configuration-gui-preview-mismatch = L’aperçu ne correspond pas à l’UUID et à la révision sélectionnés. Conservez les champs et demandez un nouvel aperçu.

configuration-gui-preview-policy = { $mode } · { $streams } flux au maximum · { $rate }

configuration-gui-profile-identity = { $id } r{ $revision }

configuration-gui-profile-is-no-longer-available-fields-are-kept-no-change = Le profil n’est plus disponible. Les champs sont conservés. Aucune modification n’a été appliquée.

configuration-gui-profile-mode = { $mode } · { $streams } flux au maximum

configuration-gui-profile-summary = { $name } r{ $revision } · { $origins }

configuration-gui-profiles = Profils

configuration-gui-proposed-destination = Destination proposée : { $destination } · { $origin }

configuration-gui-reading-this-uuid-revision-edited-fields-are-kept = Lecture de la révision de cet UUID. Les champs modifiés sont conservés.

configuration-gui-refresh-revision-and-base-keep-fields = Actualiser la révision et la base en conservant les champs

configuration-gui-remove-confirmation = Supprimer le profil « { $name } » r{ $revision }. La suppression sera refusée si une file d’attente l’utilise. Les fichiers et les tâches sont conservés.

configuration-gui-remove-profile-2 = Supprimer le profil…

configuration-gui-reply-mismatch = La réponse ne correspond pas à cette opération de configuration. Conservez le brouillon et vérifiez la révision avant de réessayer.

configuration-gui-revision-and-base-refreshed-name-keep-inherit-customize-choices-and = Révision et base actualisées. Le nom, les choix Conserver/Hériter/Personnaliser et leurs valeurs sont conservés. Vérifiez-les avant d’enregistrer ou de demander un nouvel aperçu.

configuration-gui-revision-inspected-keep-inherit-customize-and-values-are-kept-request = Révision vérifiée. Les choix Conserver/Hériter/Personnaliser et les valeurs sont conservés. Demandez un nouvel aperçu avant d’appliquer les modifications.

configuration-gui-save-configuration = Enregistrer la configuration

configuration-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid = Lecture terminée sans réponse confirmée. Actualisez de nouveau cet UUID. Les champs sont conservés et aucune modification n’a été appliquée.

configuration-gui-the-read-was-superseded-by-a-newer-change-fields-are = Une modification plus récente a remplacé le résultat de la lecture. Les champs sont conservés. Actualisez de nouveau cet UUID avant d’appliquer les modifications.

configuration-gui-these-are-recipes-within-the-daemon-profile-they-do-not = Ces modèles de transfert appartiennent au profil du démon. Ils ne créent ni processus ni compte. Les tâches et lots déjà acceptés conservent leurs réglages si un modèle ou les valeurs globales changent.

configuration-gui-this-uuid-was-retired-draft-kept-no-executable-job-can = Cet UUID a été retiré. Le brouillon est conservé, mais aucune tâche exécutable ne peut recevoir ces options.

configuration-gui-transfer-profile-name = Nom du profil de transfert

configuration-gui-transfer-profiles = Profils de transfert

configuration-gui-use-a-1-128-byte-name-without-controls-and-valid = Utilisez un nom de 1 à 128 octets sans caractère de contrôle et des valeurs de champ valides.

configuration-gui-waiting-for-confirmation-the-form-is-kept = En attente de confirmation. Le formulaire est conservé.

configuration-tui-n-new-e-edit-v-sources-x = n Nouveau  e Modifier  v Sources  x Supprimer
    Échap Paramètres  q Quitter

configuration-tui-tab-save-refresh-discard-enter-choose-esc = Tab Enregistrer/Actualiser/Abandonner  Entrée Choisir
    Échap Conserver et revenir aux paramètres

configuration-tui-x-confirm-removal-esc-keep = x Confirmer la suppression  Échap Conserver

configuration-tui-up-down-scroll-esc-back = Haut/Bas Faire défiler  Échap Retour

configuration-tui-n-new-e-edit-v-sources-x-2 = n Nouveau  e Modifier  v Sources  x Supprimer
    d Valeurs par défaut  Échap Files d’attente  q Quitter

configuration-tui-tab-fields-save-revision-enter-apply-inherit = Tab Champs/Enregistrer/Révision  Entrée Appliquer
    inherit = parent · 0 = illimité · Échap Retour

configuration-tui-x-confirm-removal-esc-back = x Confirmer la suppression  Échap Retour

configuration-tui-transfer-profiles = Profils de transfert

configuration-tui-transfer-defaults = Valeurs par défaut des transferts

configuration-tui-transfer-profile = Profil de transfert

configuration-tui-save = [ Enregistrer ]

configuration-tui-refresh-revision-keep-fields = [ Actualiser la révision en conservant les champs ]

configuration-tui-discard-edits-reload-observed = [ Abandonner les modifications et recharger les valeurs observées ]

configuration-tui-discard-edit-return-to-list = [ Abandonner les modifications et revenir à la liste ]

configuration-tui-a-apply-preview-esc-edit-up-down = a Appliquer l’aperçu  Échap Modifier
    Haut/Bas Faire défiler

configuration-tui-tab-fields-preview-revision-enter-choose-keep = Tab Champs/Aperçu/Révision  Entrée Choisir
    keep = valeur appliquée · inherit = modèle · Échap Retour

configuration-tui-apply-selected-fields-only = Appliquer uniquement les champs sélectionnés :

configuration-tui-input-invalid = La saisie est trop longue ou contient des caractères de contrôle. Conservez le brouillon et corrigez le champ.

configuration-tui-fields-invalid = Saisissez inherit ou une valeur explicite : mode, nombre de flux de 1 à 64, débit à partir de 0. Pour le dossier, indiquez inherit, none ou un chemin absolu.

configuration-tui-defaults-cannot-inherit = Les valeurs globales par défaut ne peuvent pas être héritées. Indiquez explicitement le mode, le nombre de flux, le débit et le dossier.

configuration-tui-profile-invalid = Utilisez un nom de 1 à 128 octets et des valeurs valides. Le brouillon est conservé.

configuration-tui-preview-identity = L’identifiant de l’aperçu est inattendu. Actualisez et demandez un nouvel aperçu.

configuration-tui-refresh-timeout = Le délai d’actualisation de l’enregistrement est dépassé. Conservez les modifications proposées et actualisez de nouveau cet UUID.

configuration-tui-retired = Cet enregistrement a été retiré. Conservez les modifications proposées et consultez le reçu dans la bibliothèque. L’action Appliquer est désactivée.

configuration-tui-refresh-identity = L’enregistrement actualisé ne correspond pas à l’UUID et à la révision relevés. Conservez les modifications proposées et actualisez de nouveau.

configuration-tui-acceptance-unproven = L’état actuel a été vérifié. L’acceptation initiale reste à confirmer. Demandez un nouvel aperçu avant d’appliquer les modifications.

configuration-tui-patch-invalid = Utilisez keep, inherit ou une valeur. Pour le dossier, indiquez keep, inherit:name ou un chemin absolu. Corrigez les champs.

configuration-tui-inspection-technical = Impossible de lire l’enregistrement. Conservez le brouillon et actualisez cet UUID. Détail technique éventuellement abrégé : { $detail }

configuration-tui-caps-stay = 0 supprime le plafond propre à la tâche. Les plafonds globaux, de l’hôte et de la file d’attente restent en vigueur.

configuration-tui-job-options-scope = Dossier modifiable en génération 0, sans fichier associé. Les plafonds restent en vigueur.

configuration-tui-default-mode = Mode

configuration-tui-default-streams = Flux

configuration-tui-default-rate = Débit de la tâche (0 = aucun plafond propre)

configuration-tui-default-directory = Dossier : none ou chemin

configuration-tui-profile-name = Nom

configuration-tui-profile-mode = Mode : inherit/auto/sequential/manual

configuration-tui-profile-streams = Flux : inherit ou 1 à 64

configuration-tui-profile-rate = Débit : inherit ou valeur à partir de 0

configuration-tui-profile-directory = Dossier : inherit/none/chemin

configuration-tui-patch-mode = Mode : keep/inherit/valeur

configuration-tui-patch-streams = Flux : keep, inherit ou 1 à 64

configuration-tui-patch-rate = Débit : keep, inherit ou valeur à partir de 0

configuration-tui-patch-directory = Dossier : keep, inherit:name ou chemin

configuration-tui-editor-revision = { $target } r{ $revision }

configuration-tui-record-revision = { $id } r{ $revision }

configuration-tui-policy-summary = { $mode } / { $streams } / { $rate }

configuration-tui-inspected-directory = Dossier : { $directory }

configuration-tui-no-directory = aucun

configuration-tui-profile-row = { $name } r{ $revision }

configuration-tui-remove-confirmation = { $name }
    { $id } r{ $revision }
    Seul le modèle sera supprimé. Réaffectez les files d’attente qui l’utilisent.

configuration-tui-preview-fields = [ Prévisualiser les champs sélectionnés ]

configuration-tui-preview-destination = Destination : { $destination }

configuration-tui-waiting = En attente de confirmation…

pc-term-status = { $phase } / r{ $revision } / époque { $epoch }

pc-term-cohort = Groupe : { $total } · En attente : { $pending } · En pause : { $paused }

pc-term-settled = Repris : { $continued } · Ignorés : { $skipped }

pc-term-intent = Opération demandée : { $action } { $id }

pc-term-refreshed = État actualisé.

pc-term-confirmed = Opération confirmée. Vérifiez les tâches ignorées avant de les reprendre individuellement.

pc-term-indeterminate = Résultat à confirmer. F5 consulte le reçu exact sans répéter la demande.

pc-term-await-barrier = Mise en pause : en attente de la fin des écritures et de la publication des fichiers.

pc-term-await-receipt = En attente du reçu du démon.

pc-term-discarded = Suivi abandonné. L’opération du démon n’a été ni répétée ni annulée. Vérifiez l’état avant toute autre action.

pc-term-refresh-first = Vérifiez le résultat en attente et actualisez l’état avant de modifier le profil.

pc-term-wait-barrier = Attendez la fin des écritures et de la publication avant de continuer.

pc-term-wait-ack = En attente du reçu du démon. La fin des écritures et de la publication reste à confirmer.

pc-term-title = Liquid | Contrôle du profil

pc-term-unavailable = État indisponible. Actualisez.

pc-term-schedule-review = Vérifiez la planification. Les nouveaux démarrages sont bloqués. Appuyez sur Échap puis sur F7 pour examiner ou désactiver le planning. Le contrôle manuel du profil peut rester ouvert.

pc-term-stale = Dernier état observé. Actualisez avant d’agir.

pc-term-held = Les tâches retenues et les pauses individuelles conservent leur état.

pc-term-may-skip = La reprise peut ignorer les tâches qui nécessitent une intervention.

pc-term-pause = Mettre les transferts du profil en pause

pc-term-continue = Reprendre le groupe et autoriser les nouveaux démarrages

pc-term-refresh = Actualiser et réconcilier l’état

pc-term-discard = Abandonner la demande non confirmée

pc-term-footer = Tab/Flèches Choisir l’action  Entrée Appliquer  F5 Actualiser
    Échap Retour  Page préc./Page suiv. Informations

pc-term-help = Mettre les transferts du profil en pause et reprendre les tâches récupérables du groupe.

pc-term-help-show = Afficher l’admission de nouvelles tâches, les écritures et publications en attente et le résultat de la dernière opération sur le profil.

pc-term-help-pause = Mettre les transferts actifs en pause et bloquer les nouveaux démarrages. Les tâches retenues conservent leur état.

pc-term-help-continue = Autoriser les nouveaux démarrages et reprendre uniquement les tâches récupérables du groupe mis en pause.

pc-term-help-request-id = UUID de cette demande. Conservez aussi --revision si la réponse est perdue.

pc-term-help-revision = Révision observée du contrôle du profil. Si elle est omise, elle est lue une seule fois.

pc-term-unexpected = Réponse inattendue du contrôle du profil. Actualisez avant d’agir.

pc-term-reconcile = Consultez profile-control show et conservez ces arguments :

pc-term-unconfirmed = Opération sur le profil à confirmer.

pc-term-keep-paused = Maintenir la pause manuellement

pc-term-keep-paused-scope = Cette pause deviendra manuelle. Les transferts resteront en pause à l’ouverture de la prochaine plage horaire.

browser-settings-title = Intégration au navigateur

browser-settings-description = Installation de l’hôte et profil associé

browser-gui-keyboard = Tab pour passer d’une action à l’autre · F5 pour actualiser · Échap pour revenir aux paramètres

browser-tui-help = F5 Actualiser · Haut/Bas Faire défiler · Échap Retour

browser-cli-help-status = Vérifier l’installation locale de l’hôte sans démarrer le démon.

browser-status-loading = Vérification de l’installation…

browser-status-idle = Sélectionnez Actualiser pour vérifier l’installation locale.

browser-status-refresh = Actualiser

browser-phase-unsupported = Le diagnostic de l’hôte est indisponible sur cette plateforme.

browser-phase-absent = L’hôte Liquid n’est pas installé pour cet utilisateur.

browser-phase-partial = L’installation de l’hôte est incomplète.

browser-phase-installed = Les fichiers d’installation de l’hôte ont été vérifiés.

browser-phase-conflict = Certains fichiers sont en conflit avec l’installation de l’hôte.

browser-phase-removing = La suppression de l’hôte est en attente.

browser-role-executable = Exécutable de l’hôte

browser-role-chromium = Manifeste Chromium

browser-role-firefox = Manifeste Firefox

browser-role-binding = Association au profil

browser-state-missing = manquant

browser-state-owned = vérifié

browser-state-foreign = extérieur à cette installation

browser-state-modified = modifié

browser-artifact-line = { $role } · { $state }

browser-profile-matches = L’hôte est associé au profil actuel.

browser-profile-differs = L’hôte est associé à un autre profil.

browser-environment-matches = L’hôte utilise le dossier de données actuel.

browser-environment-differs = L’hôte utilise un autre dossier de données.

browser-next-absent = Vérifiez les chemins et les permissions avec liquid-native-install plan.

browser-next-partial = Exécutez liquid-native-install doctor avant de réparer l’installation à l’aide de son identifiant.

browser-next-installed = Ouvrez l’extension dans le navigateur associé pour tester la connexion.

browser-next-conflict = Exécutez liquid-native-install doctor pour identifier le fichier en conflit.

browser-next-removing = Exécutez liquid-native-install doctor et terminez la suppression avec l’identifiant d’installation d’origine.

browser-error-busy = Une opération est en cours. Actualisez l’état une fois l’opération terminée.

browser-error-profile = Sélectionnez un profil Liquid valide.

browser-error-installation = Impossible de valider l’enregistrement de cette installation. Consultez le diagnostic de liquid-native-install doctor.

browser-error-permission = L’accès à l’installation a été refusé. Vérifiez les permissions de votre compte.

browser-error-unavailable = Le diagnostic local est indisponible. Essayez à nouveau d’actualiser l’état.

browser-status-last = Dernière vérification réussie

browser-settings-local-group = Paramètres locaux

browser-setup-plan = Examiner l’installation

browser-setup-apply = Confirmer l’installation

browser-setup-review-removal = Examiner la suppression

browser-setup-remove = Confirmer la suppression

browser-setup-intake = Dossier de destination des liens reçus du navigateur

browser-setup-cancel = Abandonner

browser-setup-unsupported = L’enregistrement depuis Liquid nécessite un programme d’installation adapté à cette plateforme.

browser-setup-invalid-profile = Sélectionnez un profil valide avant de préparer l’enregistrement de l’hôte.

browser-setup-invalid-directory = Choisissez le chemin absolu d’un dossier existant.

browser-setup-host-missing = Installez liquid-native-host dans le même dossier que l’exécutable Liquid, puis examinez à nouveau l’installation.

browser-setup-busy = Un enregistrement est en cours. Attendez la fin de l’opération, puis actualisez l’état.

browser-setup-changed = Vérifiez le profil, les fichiers et le diagnostic de l’hôte. Examinez un nouvel aperçu avant de confirmer.

browser-setup-unavailable = L’enregistrement pour cet utilisateur est indisponible. Vérifiez les permissions et actualisez l’état.

browser-setup-receive = Le profil { $profile } recevra les liens dans { $path }.

browser-setup-targets = Fichiers que Liquid enregistrera pour cet utilisateur

browser-setup-path = { $path }

browser-setup-review-apply = Confirmez pour enregistrer l’hôte et ses deux manifestes aux emplacements indiqués.

browser-setup-plan-id = Empreinte du plan : { $id }

browser-setup-review-remove = Confirmez la suppression des quatre fichiers gérés pour l’installation { $id }. Les tâches et les téléchargements sont conservés.

browser-setup-installed = L’hôte a été enregistré. Ouvrez l’extension dans le navigateur pour vérifier la connexion.

browser-setup-removed = L’enregistrement de l’hôte a été supprimé pour cet utilisateur.
