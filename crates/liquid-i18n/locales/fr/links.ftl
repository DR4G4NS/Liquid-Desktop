## Links. Missing translations use the English catalog.

links-common-conflict = Le lot a changé. Actualisez sa révision en conservant le brouillon, puis confirmez de nouveau. ({ $code })

links-common-invalid-batch = Vérifiez le nom, le dossier et la liste. La limite est de 64 Kio et 128 lignes non vides. ({ $code })

links-common-invalid-url = Utilisez un lien direct HTTP ou HTTPS sans identifiants dans l’URL. Vérifiez cette ligne avant de l’accepter. ({ $code })

links-common-invalid-edit = Impossible d’appliquer la modification. Actualisez le lot et vérifiez ses lignes en attente. ({ $code })

links-common-unavailable = Le lot n’est plus disponible. Actualisez la liste. Les tâches acceptées sont conservées. ({ $code })

links-common-capacity = La limite de lots ou de demandes conservées est atteinte. Vérifiez les lots enregistrés avant d’en créer un autre. ({ $code })

links-common-entry-accepted = Cette ligne possède déjà une tâche acceptée. Ouvrez cette tâche pour la contrôler. Sa capture reste inchangée. ({ $code })

links-common-empty-selection = Sélectionnez au moins une ligne en attente avant d’accepter le lot. ({ $code })

links-common-destination-conflict = Plusieurs entrées utilisent la même destination. Renommez-en ou désélectionnez-en une. Les fichiers ne sont pas écrasés. ({ $code })

links-common-reference = Impossible d’établir la référence acceptée. Actualisez le lot sans créer de tâche de remplacement. ({ $code })

links-common-queue-unavailable = La file n’est plus disponible. Choisissez-en une autre et vérifiez les options avant de les appliquer. ({ $code })

links-common-input-selection = Sélectionnez de 1 à 8 fichiers texte UTF-8.

links-common-input-path = Choisissez un fichier dont le chemin est plus court (4 096 octets maximum).

links-common-input-regular = Choisissez un fichier ordinaire. Les dossiers, liens symboliques, périphériques et tubes ne peuvent pas être importés.

links-common-input-size = L’entrée dépasse 64 Kio. Divisez le fichier ou la sélection.

links-common-input-utf8 = Enregistrez la liste en texte UTF-8. Une marque BOM au début est acceptée.

links-common-input-controls = Indiquez un lien par ligne, sans caractères de contrôle autres que CR et LF.

links-common-input-lines = L’entrée dépasse 128 lignes non vides. Divisez la liste.

links-common-input-empty = L’entrée ne contient aucune ligne de lien. Choisissez une autre liste.

links-common-input-read = Impossible de lire l’intégralité de l’entrée dans un état stable. Vérifiez les droits d’accès et réessayez.

links-common-input-cancelled = Importation annulée.

links-common-input-busy = Une importation est en cours de finalisation. Attendez avant d’en lancer une autre.

links-common-input-file = Fichier { $index } : { $message }

links-common-status-accepted = Enregistré dans la file

links-common-status-started = Démarrage accepté

links-common-status-already-accepted = Déjà accepté

links-common-status-rejected = Rejeté

links-common-duplicate-url = Même URL saisie à l’identique

links-common-duplicate-destination = Même destination

links-common-duplicate-entry = ligne { $id }

links-common-duplicate-job = tâche { $id }

links-common-duplicate = { $kind }: { $target }

links-common-public-diagnostic = { $guidance }
    Message public : { $message }
    Action de récupération : { $action }
    { $notice }

links-common-diagnostic-abbreviated = Diagnostic public abrégé. L’enregistrement privé est conservé.

links-cli-input = { $message } ({ $code })

links-cli-queue-required = Indiquez --queue pour personnaliser les options du lot.

links-cli-invalid-directory = Dossier invalide.

links-cli-directory-choice = Indiquez --directory ou --inherit-directory.

links-cli-directory-required = Indiquez --directory.

links-cli-input-worker = Impossible de lire l’entrée dans les limites autorisées. Vérifiez l’accès et réessayez.

links-cli-edit-required = Indiquez --output ou --url.

links-cli-list-empty = Aucun lot. Utilisez links create ou la rubrique Liens de la TUI.

links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }

links-cli-batch = { $id }  r{ $revision }  { $name }

links-cli-snapshot = Instantané du lot : { $queue } r{ $revision } / { $mode } / { $streams } / { $origin }

links-cli-directory = Dossier : { $path }

links-cli-retired = Admission retirée : { $id } r{ $revision }. La capture d’origine est conservée et ne représente pas une tâche actuelle.

links-cli-pending-options-only = La configuration actuelle du lot décrit uniquement les entrées en attente. Elle ne permet pas de déduire les anciennes options d’une tâche.

links-cli-pending-queue = File appliquée aux lignes en attente : { $queue } / { $priority }

links-cli-origins = Politique : { $policy } · Dossier : { $directory }

links-cli-entry = { $id } [{ $selected }] { $name }  { $source }

links-cli-size-unknown = Taille inconnue

links-cli-size = Taille observée en octets : { $bytes }

links-cli-job = Tâche acceptée : { $id }

links-cli-current = Tâche actuelle : { $id } r{ $revision } / { $state }

links-cli-current-options = Options actuelles : { $mode } / { $streams } / { $rate }

links-cli-current-queue = File actuelle : { $queue } / { $priority }

links-cli-current-unavailable = Options actuelles indisponibles. La capture d’origine ne permet pas de les déduire.

links-cli-result = Ligne { $id } : { $status }

links-cli-removed = Lot retiré, tâches et fichiers conservés : { $id }

links-cli-capture-path = Destination de la capture d’origine : { $path }

links-cli-current-path = Destination actuelle : { $path }

links-cli-pending-path = Destination de la ligne en attente : { $path }

links-gui-one-link-per-line-pasting-does-not-start-downloads = Un lien par ligne. Coller ne lance aucun téléchargement.

links-gui-package-name = Nom du lot

links-gui-existing-destination-directory = Dossier de destination existant

links-gui-utf-8-file-path = Chemin du fichier UTF-8

links-gui-leave-empty-to-keep-the-private-link = Laissez vide pour conserver le lien privé

links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = Un lot accepte au plus 64 Kio de texte sans caractère NUL. Réduisez le texte saisi.

links-gui-batch-prepared-for-review-no-downloads-have-been-started = Lot prêt pour vérification. Aucun téléchargement lancé.

links-gui-review-changes-saved = Modifications de la vérification enregistrées.

links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = Options enregistrées pour les entrées en attente. Les tâches acceptées conservent leur configuration.

links-gui-batch-restored-from-the-daemon = Lot restauré depuis le démon.

links-gui-batch-removed-jobs-and-files-are-kept = Lot retiré. Les tâches et les fichiers sont conservés.

links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = Le démon n’a pas renvoyé la vérification attendue. Rechargez le lot.

links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = Attendez l’opération en cours ou enregistrez ou abandonnez la modification avant l’importation. La capture est conservée.

links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = Sélectionnez au plus huit fichiers de liens UTF-8. Aucun n’a été chargé.

links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = Lecture des fichiers en arrière-plan. L’importation prépare le texte. Vérifier enregistre le lot.

links-gui-enter-a-utf-8-file-path-with-one-link-per-line = Saisissez le chemin d’une liste de liens UTF-8 ou d’un fichier Metalink 4.

links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = Confirmez ou annulez les options du lot avant l’importation. La capture est conservée.

links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = Enregistrez ou abandonnez la modification de l’entrée avant l’importation. La capture est conservée.

links-gui-import-utf-8-link-files = Importer des fichiers de liens UTF-8

links-gui-could-not-open-the-picker-use-enter-path-to-load-a = Impossible d’ouvrir le sélecteur. Utilisez Saisir le chemin pour charger un fichier.

links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = Importation annulée. Vous pouvez modifier la capture. Si le système termine encore la lecture, attendez avant de réimporter.

links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = La capture a changé pendant la lecture. La modification a été conservée. Relancez l’importation pour la vérifier.

links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = Terminez la requête ou enregistrez ou abandonnez la modification avant de coller un autre lot. La capture précédente est conservée.

links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = La capture existante utilise une autre file, un autre héritage ou une autre politique et est conservée. Le texte entrant n’a pas été enregistré. Vérifiez la capture ou videz-la, puis copiez et collez de nouveau les liens avec les options d’ajout.

links-gui-paste-prepared-for-review-the-single-download-form-is-kept = Collage prêt pour vérification. Le formulaire de téléchargement individuel est conservé.

links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = La capture combinée dépasse 64 Kio. Le texte précédent est conservé. Réduisez ou remplacez le texte dans Liens.

links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = L’entrée contient des modifications non enregistrées. Enregistrez-les ou abandonnez-les avant de quitter.

links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = Saisissez les liens, un nom de lot et un dossier existant. Le texte est limité à 64 Kio.

links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = Aucune entrée en attente ou identité du lot modifiée. La sélection modifiée est conservée. Rien n’a été appliqué.

links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = Sélection locale conservée. La vérification fixera ses valeurs dans le démon. Rien n’a encore été téléchargé.

links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = Le lot a changé pendant la sélection. Rouvrez-le et vérifiez-le à nouveau. Aucune option n’a été appliquée.

links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = Choisissez General ou une autre file pour reconfigurer le lot. La vérification précédente est conservée.

links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = La confirmation ne correspond plus au lot ou aucune entrée n’est en attente. Vérifiez le lot à nouveau.

links-gui-save-or-discard-the-edit-before-changing-entries = Enregistrez ou abandonnez la modification avant de changer d’entrée.

links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = Indiquez un nom de fichier sans séparateurs et un dossier existant. Le démon vérifiera la destination.

links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = Enregistrez ou abandonnez la modification de l’entrée avant d’accepter le lot.

links-gui-save-or-discard-the-edit-before-removing-the-batch = Enregistrez ou abandonnez la modification avant de retirer le lot.

links-gui-custom-policy-for-pending-entries = Politique personnalisée pour les entrées en attente

links-gui-stream-ceiling-1-64 = Plafond de flux (1–64)

links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = Débit en octets/s (vide ou 0 pour aucun plafond propre)

links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = La politique personnalisée est incomplète ou invalide. Corrigez les champs avant de confirmer.

links-gui-custom-policy = Politique personnalisée

links-gui-confirm-pending-entry-options = Confirmer les options des entrées en attente

links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = Un autre client a modifié le lot. Conservez les options précédentes, rechargez la vérification et choisissez à nouveau. Cette confirmation ne sera pas appliquée.

links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = Les dossiers de TOUTES les entrées en attente seront REMPLACÉS, y compris les dossiers personnalisés. Chaque nom de fichier sera conservé. Les entrées acceptées et leurs fichiers sont préservés.

links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = La destination et son origine sont conservées pour CHAQUE ligne. Seules la file, la priorité et la politique des entrées en attente changent.

links-gui-no-directory-choose-again = Aucun dossier : choisissez à nouveau

links-gui-keep-previous-options = Conserver les options précédentes

links-gui-refresh-revision-preview-keep-fields = Actualiser la révision et l’aperçu en conservant les champs

links-gui-import-files = Importer des fichiers…

links-gui-enter-path = Saisir le chemin

links-gui-append-to-capture = Ajouter à la capture

links-gui-replace-capture = Remplacer la capture

links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = Importez des listes de liens UTF-8 ou un document Metalink 4. Limites : 64 Kio et 128 entrées.

links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = Le chargement réussi remplace le texte de la capture. Une annulation ou une erreur conserve le texte précédent.

links-gui-link-file = Fichier de liens

links-gui-load-file = Charger le fichier

links-gui-no-directory = Aucun dossier

links-gui-destination-directory = Dossier de destination

links-gui-prepare-a-batch = Préparer un lot

links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = Collez un lien par ligne, au plus 128 entrées et 64 Kio. Vérifier enregistre le brouillon sans télécharger. Les tailles restent inconnues.

links-gui-package = Lot

links-gui-batch-links-one-per-line = Liens du lot, un par ligne

links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = Le texte collé dépasse 64 Kio ou contient un caractère NUL. Rien n’a été inséré. Réduisez le texte.

links-gui-review-batch = Vérifier le lot

links-gui-batch-queue-and-inheritance = File du lot et héritage…

links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = La file, les réglages ou la configuration globale ont changé. Demandez un nouvel aperçu. Le texte, le nom, le dossier et la clé de répétition sont conservés.

links-gui-saved-batches = Lots enregistrés

links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = Les lots préparés apparaissent ici et peuvent être rouverts depuis tout client de ce profil.

links-gui-reopen = Rouvrir

links-gui-record-not-observed-reload = Enregistrement non observé. Rechargez.

links-gui-unknown-size = Taille inconnue

links-gui-edit = Modifier

links-gui-batch-entries = Entrées du lot

links-gui-edit-selected-entry = Modifier l’entrée sélectionnée

links-gui-back-to-entries = Retour aux entrées

links-gui-invalid-origin-correct-this-entry-s-link = Origine invalide. Corrigez le lien de cette entrée.

links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = Ces correspondances littérales ne prouvent pas l’identité du contenu. Vous pouvez conserver les deux entrées à des destinations différentes. Aucune n’est ignorée silencieusement.

links-gui-replace-link-optional = Remplacer le lien (facultatif)

links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = Laissez vide pour conserver le lien privé. Le démon vérifie le lien de remplacement. Seule l’origine actuelle apparaît ici.

links-gui-save-entry-changes = Enregistrer les modifications de l’entrée

links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = Des modifications ne sont pas enregistrées. L’acceptation du lot utilise uniquement la vérification enregistrée.

links-gui-discard-local-edit = Abandonner les modifications locales

links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = L’enregistrement de la tâche a été retiré. Les champs montrent la capture d’origine enregistrée par le lot. Les fichiers ont été conservés. Ce reçu ne lance ni ne récupère de tâche.

links-gui-view-receipt-in-library = Voir le reçu dans la bibliothèque

links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = Cette entrée possède déjà une tâche. Modifier la vérification du lot ne change pas son fichier et ne le duplique pas.

links-gui-open-job-in-downloads = Ouvrir la tâche dans Téléchargements

links-gui-job-record = Enregistrement de tâche

links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = Consultez la tâche par UUID ou rechargez le lot pour obtenir son enregistrement actuel. La capture est conservée et aucun autre téléchargement ne sera lancé.

links-gui-batches-new = Lots / nouveau

links-gui-save-or-discard-the-edit-before-returning-to-batches = Enregistrez ou abandonnez la modification avant de revenir aux lots.

links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = Ces options sont enregistrées. Modifier une file ne change pas le lot. Reconfigurer adopte une nouvelle révision seulement pour les entrées en attente.

links-gui-select-all = Tout sélectionner

links-gui-deselect-all = Tout désélectionner

links-gui-remove-batch = Retirer le lot…

links-gui-reconfigure-pending-queue-and-options = Reconfigurer la file et les options des entrées en attente…

links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = Un autre client a modifié le lot. Les modifications locales sont conservées. Recharger remplacera ces champs par la vérification actuelle.

links-gui-confirm-remove-this-batch = Confirmer le retrait de ce lot

links-gui-keep-batch = Conserver le lot

links-gui-save-selected-in-queue = Enregistrer la sélection en file

links-gui-add-and-start-selected = Ajouter et démarrer la sélection

links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = Enregistrer conserve les nouvelles entrées sans les démarrer. Ajouter et démarrer démarre aussi leurs tâches déjà acceptées et retenues. Les autres tâches acceptées ne redémarrent pas.

links-gui-links-and-batches = Liens et lots

links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = En attente de la confirmation du démon. La demande est conservée. N’envoyez pas d’autre opération.

links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = Lecture locale en cours. Vous pouvez contrôler les tâches dans Téléchargements. La capture est conservée jusqu’à la fin.

links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = Le système termine la lecture annulée. Vous pouvez modifier la capture. Un autre import attendra la fin de la lecture.

links-gui-cancel-read = Annuler la lecture

links-gui-retry-the-same-request = Répéter la même demande

links-gui-pending-entry-options = Options des entrées en attente

links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = General · Options explicites enregistrées pour les entrées en attente. Elles ne prouvent pas les anciennes options des tâches acceptées.

links-gui-review-updated = Vérification actualisée.

links-gui-included = inclus

links-gui-excluded = exclu

links-gui-included-2 = Inclus

links-gui-include = Inclure

links-gui-captured-file-name = Nom de fichier capturé

links-gui-file-name = Nom du fichier

links-gui-captured-directory = Dossier capturé

links-gui-this-entry-s-directory = Dossier de cette entrée

links-gui-discard-edit-and-reload = Abandonner la modification et recharger

links-gui-reload-review = Recharger la vérification

links-gui-import-complete = { $files ->
        [one] Un fichier importé. Vérifiez le texte et choisissez Vérifier le lot. Aucun téléchargement lancé.
       *[other] { $files } fichiers importés. Vérifiez le texte et choisissez Vérifier le lot. Aucun téléchargement lancé.
    }

links-gui-submission-summary = Nouvelles entrées acceptées : { $accepted } · Démarrées : { $started } · Déjà acceptées : { $existing } · À corriger : { $rejected }

links-gui-no-own-cap-aggregate = Aucun plafond propre. Les plafonds partagés restent applicables.

links-gui-policy-summary = { $mode } · { $streams } flux au maximum · { $rate }

links-gui-retired-receipt = Enregistrement retiré · { $id } · r{ $previous } → r{ $revision } · reçu { $sequence }

links-gui-job-details = Enregistrement de tâche r{ $revision } · { $state } · { $policy } · { $destination }

links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }

links-gui-with-sources = { $summary } · { $sources }

links-gui-batch-placement = Options des entrées en attente · { $queue } · Révision r{ $revision } · { $priority } · { $origin } · { $policy } · Dossier : { $directory }

links-gui-retired-provenance = { $receipt } · La capture du lien et de la destination est conservée. La file et la politique appliquées auparavant ne peuvent pas être vérifiées.

links-gui-unobserved-provenance = UUID { $id } · La capture du lien et de la destination est conservée. Sans l’enregistrement actuel, la file et la politique appliquées ne peuvent pas être vérifiées. Examinez l’UUID ou rechargez.

links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · Politique : { $policy } · Destination : { $directory }

links-gui-reconfigure-title = Reconfigurer le lot « { $name } » r{ $revision }

links-gui-configure-scope = S’applique à { $pending } entrées en attente, sélectionnées ou non. Les { $accepted } entrées déjà acceptées conservent leurs tâches et leurs options.

links-gui-new-directory-value = Nouveau dossier : { $directory }

links-gui-apply-pending = Appliquer aux { $pending } entrées en attente

links-gui-inherited-directory-value = Dossier hérité de la file : { $directory }

links-gui-batch-counts = { $entries } entrées · { $accepted } acceptées

links-gui-reopen-name = Rouvrir le lot { $name }

links-gui-state-size = { $state } · { $size }

links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }

links-gui-toggle-row = Inclure ou exclure la ligne { $id }

links-gui-source-destination = { $source } · { $destination }

links-gui-entry-heading = Entrée { $id }

links-gui-captured-origin-value = Origine capturée : { $origin }

links-gui-origin-value = Origine : { $origin }

links-gui-selected-count = { $selected } sélectionnées / { $total } · Espace total inconnu

links-gui-remove-title = Retirer le lot « { $name } »

links-gui-remove-consequence = Les { $accepted } tâches acceptées sont conservées. Seul l’enregistrement du lot est retiré. Les tâches et les fichiers sont préservés.

links-gui-observation-unavailable = Aucun état actuel des liens. La capture locale est conservée. Attendez des données valides du démon avant de vérifier ou d’appliquer les modifications.

links-gui-observation-last-known = Derniers lots et dernières files connus. La capture et les modifications sont conservées. Attendez des données actuelles du démon avant d’appliquer les modifications.

links-tui-the-capture-changed-loaded-text-was-not = La capture a changé. Le texte chargé n’a pas été appliqué. Importez-le de nouveau.

links-tui-tab-action-arrows-space-change-enter-apply = Tab Action | Flèches/Espace Modifier
    Entrée Appliquer | Échap Retour

links-tui-reading-esc-cancel-d-downloads-ctrl-c = Lecture en cours, Échap Annuler | d Téléchargements
    Ctrl+C Quitter

links-tui-waiting-esc-downloads-ctrl-c-quit = En attente, Échap Téléchargements | Ctrl+C Quitter

links-tui-f2-esc-back-up-down-scroll = F2/Échap Retour  Haut/Bas Faire défiler

links-tui-up-down-pageup-pagedown-scroll-j-job = Haut/Bas/Page préc./Page suiv. Faire défiler
    j Tâche | Échap/Entrée Retour

links-tui-g-confirm-pending-options-esc-enter-back = g Confirmer les options en attente
    Échap/Entrée Revenir sans appliquer

links-tui-n-new-f-import-enter-open-d = n Nouveau | f Importer | Entrée Ouvrir
    d Téléchargements

links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Entrée Champ | Ctrl+G File
    Ctrl+O Politique  F2 Sources  Échap Lots

links-tui-tab-action-enter-line-button-esc-back = Tab Action | Entrée Ligne/Bouton
    Échap Retour | Ctrl+U Effacer les chemins

links-tui-space-mark-all-none-e-edit-v = Espace Marquer  */- Tout/Aucun  e Modifier  v Options
    Ctrl+G File  Ctrl+O Politique  f Importer
    h Enregistrer  i Démarrer  j Tâche  x Retirer  H Bibliothèque

links-tui-tab-field-enter-apply-blank-url-keeps = Tab Champ | Entrée Appliquer | URL vide = conserver | Échap Retour

links-tui-h-confirm-save-esc-back = h Confirmer l’enregistrement | Échap Retour

links-tui-i-confirm-start-esc-back = i Confirmer le démarrage | Échap Retour

links-tui-x-confirm-remove-batch-only-esc-back = x Confirmer le retrait du lot seul | Échap Retour

links-tui-capture-values-and-sources = Valeurs et sources de la capture

links-tui-last-preview-draft-changed = Dernier aperçu, brouillon modifié

links-tui-no-daemon-values-ctrl-g-previews = Aucune valeur du démon. Ctrl+G affiche l’aperçu.

links-tui-0-no-job-cap-global-host-caps = 0 supprime le plafond de la tâche. Les plafonds global, par hôte et par file restent applicables.

links-tui-all-pending-including-edited-paths-names-kept = TOUTES les entrées en attente, y compris les chemins modifiés.
    Les noms et les entrées acceptées sont conservés.
    Le dossier des entrées en attente est remplacé par celui de la file.

links-tui-options-of-all-pending-entries-only-each = Options de TOUTES les entrées en attente uniquement.
    Chaque destination et son origine sont conservées.
    Les entrées et les tâches acceptées sont préservées.

links-tui-applied-queue = File appliquée

links-tui-priority = Priorité

links-tui-policy = Politique

links-tui-directory = Dossier

links-tui-captured-destination = Destination capturée

links-tui-captured-origin = Origine capturée

links-tui-previous-applied-options-are-not-verifiable-from = Cette capture ne permet pas de vérifier les options appliquées auparavant. La configuration actuelle du lot décrit uniquement les entrées en attente.

links-tui-retired-acceptance = Admission retirée

links-tui-original-capture-data-not-current-job-options = Données de la capture d’origine, sans les options actuelles de la tâche. Cette entrée reste acceptée et ne crée aucun nouveau téléchargement.

links-tui-accepted-actual-job-options-j-opens-effective = Acceptée : options réelles de la tâche. j ouvre sa politique effective.

links-tui-refresh-batch-or-press-j-to-inspect = Actualisez le lot ou appuyez sur j pour examiner le même UUID. Cette entrée reste acceptée.

links-tui-links-one-per-line-64kib = Liens : un par ligne, 64 Kio

links-tui-inherited-directory-field-unused = Dossier hérité (champ inutilisé)

links-tui-package-batch = Lot

links-tui-create-review-no-transfer = [ Créer la vérification sans transfert ]

links-tui-import-files = [ Importer des fichiers… ]

links-tui-utf-8-files-up-to8-one-per = Listes de liens, Metalink 4

links-tui-reading-files-capture-is-kept = Lecture des fichiers, capture conservée

links-tui-esc-cancel-read = [ Échap Annuler la lecture ]

links-tui-d-downloads-read-in-background = d Téléchargements, lecture en arrière-plan

links-tui-no-batches-n-new-or-paste-links = Aucun lot. n Nouveau ou collez des liens.
    Vérifiez avant de démarrer.

links-tui-batch = Lot

links-tui-selected = Sélectionnées

links-tui-full-destination-name = Chemin de destination et nom complets

links-tui-new-url-blank-keeps = Nouvelle URL (vide pour conserver)

links-tui-stored-url-stays-private-change-destination-to = L’URL enregistrée reste privée.
    Changez la destination pour conserver les deux.

links-tui-apply-revision = [ Appliquer la révision ]

links-tui-remove-batch-only = Retirer uniquement le lot

links-tui-save-selected = Enregistrer la sélection

links-tui-start-selected = Démarrer la sélection

links-tui-jobs-and-files-are-preserved = Les tâches et les fichiers sont conservés.

links-tui-duplicates-are-literal-evidence-not-identity-go = Les doublons indiquent une correspondance littérale sans prouver l’identité du contenu. Revenez en arrière pour conserver les deux avec des destinations différentes. Les refus sont indiqués par ligne. Taille inconnue.

links-tui-size-unknown = Taille inconnue

links-tui-retired = Retirée

links-tui-error = Erreur

links-tui-reload = Recharger

links-tui-warning = Avertissement

links-tui-ready = Prêt

links-tui-retired-acceptance-original-capture = Admission retirée, capture d’origine

links-tui-policy-prepared = Politique préparée localement. Ctrl+G permet de vérifier la file et la portée.

links-tui-pending-capture = Attendez la confirmation en attente dans Liens. La capture est conservée.

links-tui-invalid-paste = Texte collé invalide ou supérieur à 64 Kio. La capture est conservée. Divisez la liste ou retirez les caractères de contrôle.

links-tui-invalid-input = Saisie invalide ou trop longue. Corrigez le champ. Le brouillon est conservé.

links-tui-no-pending-config = Aucune entrée en attente à configurer. Les tâches acceptées gardent leurs options.

links-tui-no-pending-options = Aucune entrée en attente. j ouvre les options de chaque tâche.

links-tui-recipe-preview = Ctrl+G : afficher l’aperçu et accepter les réglages avant de créer le lot.

links-tui-incomplete-response = Réponse de lot incomplète. Conservez le brouillon et examinez la même demande avant de réessayer.

links-tui-batch-removed = Lot retiré, tâches et fichiers conservés.

links-tui-retry-notice = Répétez la même action si nécessaire. La clé et la révision sont conservées.

links-tui-read-cancelled = Lecture annulée, capture conservée.

links-tui-technical-error = Impossible de préparer la destination. Vérifiez le chemin. Le brouillon est conservé. Détail technique éventuellement abrégé : { $detail }

links-tui-imported-count = { $files ->
        [one] { $files } fichier chargé. Vérifiez avant de créer le lot. Aucun téléchargement lancé.
       *[other] { $files } fichiers chargés. Vérifiez avant de créer le lot. Aucun téléchargement lancé.
    }

links-tui-submission-counts = Acceptées : { $accepted } · Démarrées : { $started } · Rejetées : { $rejected }

links-tui-field-value = { $label }: { $value }

links-tui-policy-values = { $mode } / { $streams } / { $rate }

links-tui-global-stamp = Révision globale de référence r{ $revision }

links-tui-queue-stamp = File { $id } r{ $revision }

links-tui-identity = { $name }
    { $id }
    r{ $revision }

links-tui-queue-pending = { $name } r{ $revision } | { $pending } en attente

links-tui-entry-identity = Lot { $id } r{ $revision } / entrée { $entry }

links-tui-job-id = Tâche : { $id }

links-tui-retired-record = { $label }: { $id } r{ $revision }

links-tui-queue-policy-snapshot = Instantané de la file r{ $revision } : { $policy }

links-tui-queue-creation = File à la création : { $name } r{ $revision }

links-tui-append-capture = [ Ajouter à la capture ]

links-tui-replace-capture = [ Remplacer la capture ]

links-tui-back-without-reading = [ Revenir sans lire ]

links-tui-jobs = Tâches

links-tui-selection-count = { $selected }/{ $entries }

links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | { $rows } sélectionnées
    { $warnings } avertissements
    { $description }

links-tui-review-heading = { $name } | r{ $revision } | { $size }

links-tui-row-name = { $entry } { $name }

links-tui-submission-result = { $status }: { $problem }

links-tui-public-diagnostic-message = Message de diagnostic public :

links-tui-public-diagnostic-action = Action de diagnostic publique :

links-tui-public-diagnostic-abbreviated = Le diagnostic public est déjà abrégé. L’enregistrement privé est conservé.

links-package-title = Paquets

links-package-none = Aucun paquet

links-package-legacy = Paquet non enregistré lors de l’admission

links-package-create = Créer un paquet

links-package-rename = Renommer le paquet

links-package-assign = Affecter des lignes

links-package-remove = Retirer le paquet vide

links-package-unconfirmed = Modification non confirmée. Examinez le lot et ses paquets avant de décider de la suite. La modification ne sera pas renvoyée.

links-package-scope = { $action } · Lot { $batch }, révision { $revision } · Lignes : { $rows }

links-package-label = { $name } (ID { $id })

links-package-row-accepted = Ligne { $row } · Acceptée : { $label }

links-package-row-pending = Ligne { $row } · En attente : { $label }

links-package-heading = Paquets du lot { $batch } · Révision { $revision }

links-package-no-origin = Tâche { $id } : aucune origine de lot enregistrée.

links-package-origin = Tâche { $id } · Acceptée depuis le lot { $batch }, ligne { $row } · { $label }

links-package-invalid-name = [{ $code }] Saisissez un nom de 1 à 128 octets UTF-8, sans caractères de contrôle ni espaces en début ou en fin.

links-package-capacity = [{ $code }] Ce lot contient déjà 16 paquets. Retirez un paquet inutilisé avant d’en créer un autre.

links-package-not-found = [{ $code }] Ce paquet n’existe pas dans le lot. Vérifiez les identifiants actuels des paquets.

links-package-invalid-rows = [{ $code }] Indiquez de 1 à 128 identifiants distincts de lignes en attente dans ce lot.

links-package-entry-accepted = [{ $code }] Une ligne acceptée conserve son paquet d’origine. Retirez cette ligne de la modification.

links-package-not-empty = [{ $code }] Déplacez les lignes en attente hors du paquet avant de le retirer.

links-package-group = { $label } · Sélectionnées : { $selected } · En attente : { $pending } · Acceptées : { $accepted }

links-package-space = { $unknown ->
        [0] Lignes en attente sélectionnées · Total en octets : { $bytes } · Tailles inconnues : 0.
       *[other] Lignes en attente sélectionnées · Sous-total connu en octets : { $bytes } · Tailles inconnues : { $unknown } · Total inconnu.
    }

links-package-all-selected = Sélection dans l’ensemble des paquets : { $count }. Le regroupement ne change pas l’ordre d’envoi.

links-package-tui-open = P Paquets

links-package-tui-keys = Gauche/Droite Groupe · Haut/Bas Ligne · Espace Marquer · N Créer · R Renommer · A Affecter · D Retirer · F5 Actualiser · Échap Retour

links-package-tui-name-keys = Entrée Vérifier · Échap Retour

links-package-tui-confirm-keys = Y Appliquer · Page préc./suiv. Faire défiler · Échap Retour. Après un conflit ou une modification non confirmée, F5 actualise et Entrée vérifie la nouvelle révision.

links-package-tui-origin = F8 Origine

links-package-tui-origin-keys = F5 Actualiser · Haut/Bas Faire défiler · Échap Retour

links-package-cli-help = Consulter ou modifier les paquets d’un lot. Une modification exige sa révision observée.

links-package-cli-list = Afficher les paquets et les lignes de la révision exacte demandée.

links-package-cli-origin = Consulter l’origine de lot enregistrée pour une tâche.

links-package-cli-name = Nom du paquet : de 1 à 128 octets UTF-8, sans espaces en début ou en fin.

links-package-cli-rows = Identifiants explicites des lignes en attente, séparés par des virgules ou des espaces.

links-package-cli-revision = Utiliser la révision observée du lot. Tout conflit doit être vérifié.

links-package-cli-none = Retirer l’affectation au paquet pour les seules lignes indiquées.

links-package-cli-package = Identifiant positif d’un paquet de ce lot.

links-package-cli-reread = Les lectures des paquets et du lot ne correspondent plus à la même révision. Examinez le lot de nouveau.

links-package-refresh = Actualiser les paquets

links-package-back = Retour

links-package-confirm = Confirmer la modification

links-package-name = Nom du paquet

links-package-mark-row = Marquer ou démarquer la ligne

links-package-inspect-origin = Consulter l’origine de lot

links-package-pending = En attente de confirmation…

links-package-review = Vérifier la modification du paquet

links-package-detail-stale = Le lot a changé. Actualisez ses paquets et vérifiez le brouillon avant de l’appliquer.

links-package-marks = Lignes marquées : { $rows }

links-package-prev = Groupe précédent

links-package-next = Groupe suivant

links-gui-drop-occupied = Terminez ou fermez l’éditeur ou l’opération en cours, puis déposez les liens de nouveau. Votre position et la capture sont conservées.

links-gui-drop-line = Le lien déposé à la ligne { $line } n’est pas une URL HTTP(S) valide sans identifiants, ou dépasse 8 192 octets. Aucun ajout.

links-gui-drop-invalid = Déposez un ou plusieurs liens HTTP(S) sans identifiants. Aucun ajout.

links-gui-drop-read-failed = Liquid n’a pas pu lire les données déposées. Votre brouillon est conservé. Déposez à nouveau les liens ou copiez-les et collez-les dans Liens.

links-gui-drop-limit = La capture dépasserait 128 liens ou 64 Kio. Raccourcissez la liste, puis déposez-la de nouveau. Aucun ajout.

links-gui-drop-controls = La capture existante contient des caractères de contrôle. Modifiez-la avant de déposer des liens. Aucun ajout.

links-gui-drop-prepared = Les liens déposés ont été ajoutés à la capture. Vérifiez la liste avant d’enregistrer un lot.

links-gui-drop-dismiss = Fermer

clipboard-title = Presse-papiers

clipboard-watch = Surveiller les liens copiés (F9)

clipboard-suspend = Presse-papiers surveillé · Arrêter (F9)

clipboard-https = HTTPS uniquement

clipboard-review = Ajouter le lien copié au brouillon

clipboard-added = Lien copié ajouté au brouillon. Vérifiez-le avant d’enregistrer.

clipboard-unavailable = La surveillance est indisponible dans cette session. Collez les liens dans le brouillon.

clipboard-starting = Connexion au presse-papiers…

clipboard-finish-editor = Terminez la modification ou l’opération en cours, puis ajoutez le lien copié au brouillon.

clipboard-tui-paste = F8 Coller
clipboard-tui-append = F8 Ajouter
clipboard-tui-appended = Ajouté. Vérifiez avant d’enregistrer.
clipboard-tui-ssh = Presse-papiers désactivé via SSH.
clipboard-tui-reading = Lecture du presse-papiers…
clipboard-tui-paste-failed = Échec du collage. Vérifiez le texte.
clipboard-tui-start = F9 Détecter les liens copiés

clipboard-tui-unavailable = Coller manuellement · F9 Réessayer la surveillance

clipboard-tui-starting = Connexion au presse-papiers · F9 Arrêter

clipboard-tui-active = Presse-papiers surveillé · F9 Arrêter

clipboard-tui-https = HTTPS, sans ? ni # · Ctrl+T Filtre

clipboard-tui-http = HTTP/HTTPS, sans ? ni # · Ctrl+T Filtre

clipboard-tui-review = Ctrl+Y Ajouter le lien copié au brouillon

clipboard-rule = Liens HTTP(S) sans identifiants, requête ni fragment.

clipboard-stopping = Arrêt de la surveillance du presse-papiers…

clipboard-failed = Impossible de surveiller le presse-papiers. Vérifiez les autorisations de la session, réessayez ou collez les liens manuellement.

clipboard-tui-failed = Erreur du presse-papiers · F9 Réessayer ou coller

clipboard-tui-permission = Vérifier l’autorisation ou coller · F9 Réessayer

clipboard-permission = Autorisez Liquid à lire le presse-papiers dans les paramètres système ou collez les liens manuellement.

links-metalink-invalid = Un document Metalink 4 nécessite pour chaque fichier un nom simple, un SHA-256 du fichier entier et une à cinq URL HTTP(S). ({ $code })

links-metalink-separate = Importez chaque document XML séparément dans une capture vide.

links-metalink-reference = SHA-256 Metalink { $hash } · URL de remplacement : { $count }

links-xml-invalid = Utilisez un seul document Metalink 4 en UTF-8 sans DTD. Limites : 64 Kio et 4 096 nœuds XML. ({ $code })
