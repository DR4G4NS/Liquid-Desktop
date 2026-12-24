## Schedule. Missing translations use the English catalog.

schedule-enabled = Activé

schedule-disabled = Désactivé

schedule-not-set = Non configuré

schedule-yes = Oui

schedule-no = Non

schedule-day-mon = Lundi

schedule-day-tue = Mardi

schedule-day-wed = Mercredi

schedule-day-thu = Jeudi

schedule-day-fri = Vendredi

schedule-day-sat = Samedi

schedule-day-sun = Dimanche

schedule-result-idle = Aucune action en attente

schedule-result-saved = Enregistré sans activation

schedule-result-disabled = Désactivé

schedule-result-removed = Supprimé

schedule-result-paused = Suspension automatique terminée

schedule-result-continued = Reprise automatique terminée

schedule-result-skipped-manual = Suspension manuelle conservée

schedule-result-waiting-barrier = En attente des écritures en cours

schedule-result-deferred-quota = Reprise en attente de quota

schedule-result-manual-override = Contrôle manuel jusqu’à la prochaine transition

schedule-result-clock-behind = L’horloge précède la dernière transition confirmée

schedule-result-needs-review = Vérification requise avant d’admettre de nouveaux téléchargements

schedule-month-jan = janvier

schedule-month-feb = février

schedule-month-mar = mars

schedule-month-apr = avril

schedule-month-may = mai

schedule-month-jun = juin

schedule-month-jul = juillet

schedule-month-aug = août

schedule-month-sep = septembre

schedule-month-oct = octobre

schedule-month-nov = novembre

schedule-month-dec = décembre

schedule-date = { $day } { $month } { $year }, { $clock }

schedule-date-utc = { $date } UTC

schedule-date-transition = { $local } ({ $offset }, UTC { $utc })

schedule-date-unavailable = Date indisponible

schedule-problem-conflict = Un autre client a modifié cette planification. Actualisez son état et adoptez explicitement la révision correspondante avant de renvoyer la demande. Code : { $code }.

schedule-problem-stale = Cet aperçu a expiré. Actualisez-le et vérifiez ses effets avant l’activation. Code : { $code }.

schedule-problem-indeterminate = Le résultat n’a pas été confirmé. Conservez l’identifiant de la requête et consultez l’état avant de répéter l’opération. Code : { $code }.

schedule-problem-owner-limit = Cette suspension dépasse le nombre de tâches qu’elle peut contrôler. Réduisez le nombre de tâches actives et vérifiez à nouveau. Code : { $code }.

schedule-problem-not-configured = Aucune planification enregistrée. Enregistrez d’abord un créneau désactivé et vérifiez son aperçu avant de l’activer. Code : { $code }.

schedule-problem-quota = Le quota de métadonnées disponible est insuffisant. Consultez Ressources ou retirez les enregistrements devenus inutiles, puis actualisez l’état. Code : { $code }.

schedule-problem-origin = Cet identifiant relève du contrôle automatique. Utilisez un nouvel identifiant pour une nouvelle action manuelle. Code : { $code }.

schedule-problem-input = Planification invalide. Vérifiez les jours, les heures de début et de fin distinctes et le fuseau IANA. Conservez votre brouillon. Code : { $code }.

schedule-problem-calendar = Un créneau dépasse le calendrier pris en charge. Vérifiez la date et le fuseau, puis demandez un nouvel aperçu. Code : { $code }.

schedule-problem-invalid-view = L’état reçu est invalide. La dernière vue valide est conservée. Actualisez-la avant d’agir. Code : { $code }.

schedule-problem-zone = Ce fuseau IANA est absent des données de fuseaux de cette version du démon. Vérifiez son nom exact et demandez un autre aperçu. Code : { $code }.

schedule-problem-technical = Erreur technique sans traduction spécifique ({ $code }). Consultez le diagnostic de l’opération et actualisez son état avant de la répéter.

schedule-gui-activation-requirements = Enregistrez d’abord cette configuration désactivée. Pour l’activer, il faut la même configuration, un aperçu actuel et les révisions observées de la planification et du profil.

schedule-gui-back = Retour à la planification

schedule-gui-disable = Désactiver la planification

schedule-gui-disabled-description = Planification enregistrée et désactivée.

schedule-gui-discard-tracking = Abandonner le suivi local

schedule-gui-draft-only = Aucune planification enregistrée. Ces champs constituent un brouillon local.

schedule-gui-edge-close = Fermer le créneau

schedule-gui-edge-open = Ouvrir le créneau

schedule-gui-editor-policy = Un créneau hebdomadaire pour le profil. Heure locale inexistante : ignorer tout le créneau. Heure répétée : prendre la première occurrence. Au réveil : appliquer uniquement la transition la plus récente.

schedule-gui-enable = Activer la planification

schedule-gui-enabled-description = Planification activée dans le démon.

schedule-gui-end-label = Fin · HH:MM

schedule-gui-field-days-error = Sélectionnez au moins un jour de début.

schedule-gui-field-end-error = Fin : indiquez HH:MM, à une heure différente du début. Une heure antérieure termine le créneau le lendemain.

schedule-gui-field-start-error = Début : indiquez HH:MM entre 00:00 et 23:59.

schedule-gui-field-zone-error = Fuseau : indiquez un nom IANA en ASCII d’au plus 64 octets, par exemple America/Mexico_City.

schedule-gui-last-known = Dernier état connu. Actualisez les données du démon avant d’agir.

schedule-gui-notice-confirmed = Reçu de l’opération confirmé. Vérifiez le résultat de la planification. La suspension peut encore attendre la fin des écritures.

schedule-gui-notice-discarded = Suivi local abandonné. L’opération du démon n’a été ni annulée ni répétée.

schedule-gui-notice-refreshed = État et révision actualisés. Le brouillon est conservé.

schedule-gui-operation-scope = Enregistrer désactive la planification. La désactiver ou la retirer ne relance pas le profil. Les tâches retenues et les pauses individuelles sont conservées. Le démon continue après fermeture du client. Il ne réveille pas l’ordinateur et n’agit pas à l’arrêt.

schedule-gui-overnight = Se termine le lendemain du jour de début sélectionné.

schedule-gui-owns-pause = Cette planification a déclenché la suspension. Elle ne peut reprendre que les tâches récupérables qu’elle a suspendues.

schedule-gui-preview-action = Aperçu sans effet

schedule-gui-preview-closed-effect = Une activation immédiate bloquerait les nouveaux départs et demanderait la suspension des transferts si le profil était ouvert. Les pauses manuelles sont conservées. Les écritures et publications doivent se terminer.

schedule-gui-preview-expired = L’aperçu a expiré ou l’état a changé. Actualisez-le avant d’activer la planification.

schedule-gui-preview-open-effect = Une activation immédiate ne peut reprendre qu’une pause déclenchée par cette planification. Une pause manuelle reste en vigueur.

schedule-gui-preview-pending = L’aperçu apparaîtra lorsque le démon aura renvoyé son calendrier. Sa consultation n’active pas la planification.

schedule-gui-preview-title = Aperçu de la planification

schedule-gui-refresh-preview = Actualiser l’aperçu

schedule-gui-refresh-state = Actualiser l’état et la révision · F5

schedule-gui-remove = Retirer la planification

schedule-gui-save = Enregistrer sans activer

schedule-gui-stale-revision = Un autre client a modifié cette planification. Actualisez sa révision. Les champs modifiés sont conservés.

schedule-gui-start-days = Jours de début

schedule-gui-start-label = Début · HH:MM

schedule-gui-title = Planification hebdomadaire du profil

schedule-gui-unknown-help = Consultez le reçu de la même requête. Abandonner le suivi n’annule ni ne répète les effets du démon.

schedule-gui-unobserved = Planification pas encore consultée.

schedule-gui-waiting-response = En attente d’une réponse. Le brouillon est conservé.

schedule-gui-zone-label = Fuseau IANA · explicite

schedule-gui-field-aria = { $label }, exemple : { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = Détail technique éventuellement abrégé : { $details }

schedule-gui-manual-until = Contrôle manuel jusqu’à { $until }

schedule-gui-last-transition = Dernière transition enregistrée : { $time }

schedule-gui-preview-meta = IANA { $version } · UTC et décalage explicites · Calculé le { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day } : sélectionné

schedule-gui-day-unselected = { $day } : non sélectionné

schedule-gui-omitted = { $count ->
        [0] Aucun créneau omis pour cause d’heure locale inexistante sur la période.
        [one] Un créneau omis pour cause d’heure locale inexistante sur la période.
       *[other] { $count } créneaux omis pour cause d’heure locale inexistante sur la période.
    }

schedule-gui-phase-awaiting-ack = En attente de confirmation

schedule-gui-phase-awaiting-barrier = En attente de la synchronisation des écritures

schedule-gui-phase-settled = État confirmé

schedule-gui-phase-rejected = Requête rejetée

schedule-gui-phase-indeterminate = Résultat non confirmé. Vérifiez l’état actuel.

schedule-gui-phase-reconciled = État observé. L’acceptation initiale reste non établie.

schedule-gui-error-preview-changed = La planification ou le profil a changé. Actualisez l’état et l’aperçu. Le brouillon est conservé.

schedule-gui-error-read-timed-out = Le délai de lecture a expiré. Demandez explicitement une actualisation. Le brouillon est conservé.

schedule-tui-refreshed-conflict = Modifications conservées. Comparez les révisions et choisissez Utiliser la révision actuelle avant une nouvelle demande. Affichez de nouveau l’aperçu.

schedule-tui-refreshed = État actualisé, modifications locales conservées.

schedule-tui-read-expired = Le délai de lecture a expiré. F5 relance la lecture. Le brouillon et la demande en attente sont conservés.

schedule-tui-preview-unconfirmed = Aperçu non confirmé. Conservez les modifications et redemandez-le.

schedule-tui-preview-mismatch = Les modifications ont changé ou la réponse ne correspond pas à la demande. Demandez un nouvel aperçu.

schedule-tui-conflict-guidance = F5 conserve les modifications. Comparez les révisions et choisissez Utiliser la révision actuelle avant d’enregistrer à nouveau.

schedule-tui-receipt-confirmed = Reçu confirmé. Enregistrer, désactiver ou retirer ne reprend jamais le profil.

schedule-tui-preview-blocked = Actualisez et rapprochez l’opération en attente avant de demander un autre aperçu.

schedule-tui-complete-editor = Enregistrez un créneau désactivé ou terminez d’abord la saisie.

schedule-tui-profile-observation-required = Une observation valide de la commande du profil est requise.

schedule-tui-requesting-preview = Aperçu demandé au démon. Rien n’est enregistré ni activé.

schedule-tui-mutation-blocked = Actualisez ou consultez le reçu en attente. La demande ne sera pas répétée.

schedule-tui-enable-stale = Seul le créneau enregistré peut être activé, avec un aperçu récent et la même révision de profil. Demandez un nouvel aperçu.

schedule-tui-paste-invalid = Collez une seule ligne respectant la limite de ce champ.

schedule-tui-discard-prefix = Demande locale abandonnée :

schedule-tui-discard-effect = L’effet du démon n’a été ni répété ni annulé.

schedule-tui-rebased = Base actualisée, champs conservés. Vérifiez avant d’enregistrer.

schedule-tui-field-limit = Limite du champ atteinte. La saisie n’a pas été tronquée.

schedule-tui-action-edit = Modifier le créneau hebdomadaire

schedule-tui-action-preview-saved = Afficher l’aperçu du créneau enregistré

schedule-tui-action-disable = Désactiver sans reprendre

schedule-tui-action-review-enable = Vérifier l’activation

schedule-tui-action-remove = Retirer la configuration

schedule-tui-action-refresh = Actualiser l’état ou le reçu

schedule-tui-action-back = Retour

schedule-tui-action-create = Créer ou reprendre un brouillon local

schedule-tui-action-enable = Activer le créneau actuel

schedule-tui-action-preview-back = Revenir en conservant les modifications

schedule-tui-action-preview-refresh = Actualiser l’aperçu

schedule-tui-action-remove-confirm = Retirer en conservant l’état du profil

schedule-tui-action-remove-keep = Conserver la configuration

schedule-tui-action-discard-tracking = Abandonner la demande locale

schedule-tui-request-preview = Demandez un aperçu.

schedule-tui-remove-explanation = Retirer cette planification n’ouvre pas l’admission et ne modifie ni les tâches ni les fichiers.

schedule-tui-unavailable = Planification indisponible. F5 consulte l’état.

schedule-tui-stale = Dernière observation connue. Actualisez avant toute modification.

schedule-tui-reading = Lecture de l’état ou du reçu…

schedule-tui-preview-computing = Calcul de l’aperçu par le démon…

schedule-tui-cannot-enable = Activation impossible. Enregistrez le créneau ou actualisez l’aperçu et la révision de contrôle (CAS).

schedule-tui-help-days = Gauche/Droite Jour  Espace Basculer  Tab Champ
    Échap Conserver  F5 État

schedule-tui-help-edit = Tab Champ/Action  Entrée Choisir
    Échap Conserver  F5 État  Ctrl+U Effacer

schedule-tui-help-actions = Tab Action  Entrée Choisir  Échap Retour
    F5 État  Page préc./suiv. Informations

schedule-tui-editing = Modification en cours

schedule-tui-current = actuel

schedule-tui-policies = Enregistrer désactive sans reprendre. Heure inexistante : ignorer le créneau. Heure doublée : première occurrence. Après interruption : dernière transition.

schedule-cli-overnight = Se termine le lendemain

schedule-cli-empty = Créez un créneau hebdomadaire pour ce profil.

schedule-cli-admission-blocked = La planification bloque l’admission. Vérifiez-la ou désactivez-la. La commande manuelle du profil peut néanmoins autoriser l’admission.

schedule-cli-preview-readonly = Aperçu sans activation ni enregistrement.

schedule-cli-preview-current-open = Maintenant : seule une pause déclenchée par cette planification pourrait être levée.

schedule-cli-preview-current-close = Maintenant : une suspension du profil attendrait les écritures en cours.

schedule-cli-preview-policies = Heure inexistante : ignorer le créneau | Heure doublée : première occurrence | Interruption : dernière transition

schedule-cli-unknown-guidance = Consultez schedule get avant de répéter la demande. Conservez à l’identique le nonce, la révision et les paramètres.

schedule-tui-day-mon = Lu

schedule-tui-day-tue = Ma

schedule-tui-day-wed = Me

schedule-tui-day-thu = Je

schedule-tui-day-fri = Ve

schedule-tui-day-sat = Sa

schedule-tui-day-sun = Di

schedule-tui-days-required = Sélectionnez au moins un jour

schedule-tui-distinct-times = Le début et la fin doivent être différents

schedule-tui-read-first = Consultez la planification avec F5

schedule-tui-technical-error = Détail technique éventuellement abrégé : { $detail }

schedule-tui-discarded = Demande locale abandonnée : { $request }. L’effet du démon n’a été ni répété ni annulé.

schedule-tui-edit-revisions = Révision modifiée r{ $revision } | actuelle r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = Jours

schedule-tui-field-start = Démarrer

schedule-tui-field-end = Fin

schedule-tui-field-zone = Fuseau IANA

schedule-tui-field-preview = Aperçu

schedule-tui-field-save = Enregistrer sans activer

schedule-tui-field-use-revision = Utiliser la révision actuelle

schedule-tui-field-discard-edit = Abandonner les modifications et charger la valeur enregistrée

schedule-tui-field-back = Revenir en conservant les modifications

schedule-tui-phase-awaiting-ack = En attente du reçu

schedule-tui-phase-awaiting-barrier = En attente des écritures

schedule-tui-phase-indeterminate = Résultat non confirmé

schedule-tui-phase-settled = Confirmé

schedule-tui-phase-rejected = Rejeté

schedule-tui-phase-reconciled = État consulté

schedule-cli-state-header = Planification r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = Dernier résultat : { $result }

schedule-cli-state-override = Contrôle manuel jusqu’à : { $time }

schedule-cli-state-transition = Dernière transition : { $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = Reçu : { $request } / { $digest }

schedule-cli-preview-computed = Calculé le : { $time } | tzdb { $version }

schedule-cli-preview-open = Autoriser | { $time }

schedule-cli-preview-close = Suspendre | { $time }

schedule-cli-preview-omitted = Créneaux omis : { $count }

schedule-cli-preview-stamp = Empreinte : { $stamp }

schedule-cli-error-days = Indiquez les jours ISO séparés par des virgules : mon,tue,wed,thu,fri,sat,sun

schedule-cli-error-repeat-day = Jour de semaine en double

schedule-cli-error-empty-days = Sélectionnez au moins un jour

schedule-cli-error-stamp = L’empreinte doit contenir 64 chiffres hexadécimaux en minuscules

schedule-cli-transport-error = Réponse du démon de planification non confirmée. Détail technique : { $detail }

schedule-cli-unknown-detail = Résultat non confirmé : { $detail }

schedule-cli-unknown-intent = Conservez cette demande : { $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = Planification hebdomadaire du profil avec aperçu et activation explicites.

schedule-cli-help-policies = Enregistrer désactive. Désactiver ou retirer ne reprend pas le profil. Gap=SkipWindow, Fold=Earlier, Misfire=ReconcileLatest.

schedule-cli-help-get = Lire la configuration, la dérogation manuelle et le dernier résultat sans exécuter d’action.

schedule-cli-help-preview = Afficher jusqu’à quatre transitions sans enregistrer ni activer.

schedule-cli-help-save = Toujours enregistrer désactivé et conserver la suspension du profil.

schedule-cli-help-enable = Activer avec l’aperçu du démon et le contrôle de révision du profil (CAS). Les tâches retenues ne démarrent pas et les échecs ne sont pas retentés.

schedule-cli-help-disable = Désactiver les effets futurs sans lever la suspension du profil.

schedule-cli-help-remove = Retirer la configuration en conservant les tâches, les fichiers et la pause en cours.

schedule-cli-help-days = Jours de début : mon,tue,wed,thu,fri,sat,sun. Le lundi correspond au bit 0.

schedule-cli-help-start = Heure locale de début HH:MM au format 24 heures.

schedule-cli-help-end = Heure de fin HH:MM différente du début. Une heure antérieure correspond au lendemain.

schedule-cli-help-zone = Nom IANA exact du fuseau, par exemple America/Mexico_City. Le démon vérifie ses règles.

schedule-cli-help-request = UUID de la demande. Conservez la révision et les paramètres d’origine lors du rapprochement.

schedule-cli-help-revision = Révision observée de la planification. En son absence, la lire une fois.

schedule-cli-help-profile-revision = Révision de la commande du profil liée à l’empreinte de l’aperçu initial.

schedule-cli-help-preview-stamp = Empreinte exacte de l’aperçu. Sans ces options, lire l’état et demander un nouvel aperçu.

schedule-cli-help-limit = Nombre de transitions, de 1 à 4.

schedule-cli-help-json = Sortie JSON versionnée, sans progression sur stdout.

schedule-cli-help-no-color = Désactiver les couleurs. NO_COLOR est également pris en compte.

schedule-cli-help-lang = Langue des messages affichés.

schedule-cli-help-profile = Profil local du démon partagé.

pc-phase-running = Admission ouverte

pc-phase-pausing = Suspension en cours, écritures à terminer

pc-phase-paused = Profil suspendu

pc-action-pause = Suspendre le profil

pc-action-continue = Reprendre le profil

pc-conflict = Le profil a changé. Actualisez son état avant d’envoyer une autre demande. Code : { $code }.

pc-barriers = Attendez la fin des écritures en cours, puis actualisez le profil. Code : { $code }.

pc-indeterminate = Consultez le reçu de la même requête avant d’agir à nouveau. Code : { $code }.

pc-invalid = L’état du profil est invalide. Actualisez la dernière observation. Code : { $code }.
