## Queues. Missing translations use the English catalog.

queues-common-conflict = Os dados mudaram desde a seleção. Atualize a revisão ou a prévia, mantenha o rascunho e confirme novamente. ({ $code })

queues-common-unavailable = A fila não está mais disponível. Atualize a lista e selecione outra. As tarefas e os arquivos foram preservados. ({ $code })

queues-common-protected = A fila General não pode ser removida. Você pode editá-la ou criar outra fila. ({ $code })

queues-common-in-use = Há tarefas ou linhas pendentes nesta fila. Mova as tarefas ou altere a fila dos lotes pendentes antes de removê-la. Os arquivos serão preservados. ({ $code })

queues-common-capacity = O limite de 32 filas ativas foi atingido. Remova uma fila sem uso. A fila General é preservada. ({ $code })

queues-common-history-capacity = O limite de 4096 solicitações de fila registradas foi atingido. Use outro perfil. As chaves anteriores são preservadas. ({ $code })

queues-common-invalid = Confira o nome de 1 a 128 bytes, o limite de 1 a 64 tarefas e o caminho absoluto do diretório. ({ $code })

queues-common-directory = Confira o diretório de destino ou a configuração de herança antes de aceitar. ({ $code })

queues-common-intention-conflict = Esta chave identifica outros parâmetros. Confira a solicitação anterior ou prepare explicitamente outra. ({ $code })

queues-common-ambiguous = Há personalizações completas e por campo ao mesmo tempo. Use uma única representação das opções. ({ $code })

queues-common-public-diagnostic = { $guidance }
    Mensagem pública: { $message }
    Ação de recuperação: { $action }
    { $notice }

queues-common-summary = { $id } r{ $revision } { $name } · { $active }/{ $limit } ativas · { $waiting } aguardando · { $held } retidas · { $aggregate }

queues-common-heading = { $id } r{ $revision } { $name }

queues-common-admission = Prioridade de admissão: { $priority } · Máximo de tarefas ativas: { $limit }

queues-common-directory-intent = Diretório configurado para novas tarefas aceitas: { $directory }

queues-common-profile = Perfil de transferência de referência: { $profile }

queues-common-global-base = Global

queues-common-inherit = Herdado. Consulte a prévia das opções efetivas.

queues-common-policy-intent = Configuração por tarefa: { $mode } / { $streams } fluxos / { $rate }

queues-common-consequences = A prioridade e o limite de tarefas ativas controlam a admissão. A velocidade do perfil de transferência vale para cada tarefa. O limite da fila é compartilhado pelos downloads HTTP dessa fila, inclusive os ativos. Alterá-lo preserva as configurações de cada tarefa.

queues-cli-input = { $message } ({ $code })

queues-cli-input-action = Revise os argumentos e tente novamente.

queues-cli-invalid-directory = Diretório inválido.

queues-cli-unavailable = Fila indisponível.

queues-cli-effective = Política efetiva para novas tarefas aceitas: { $mode } / { $streams } fluxos / { $rate }

queues-cli-removed = Fila removida. As tarefas e os arquivos foram preservados: { $id }

queues-cli-help-about = Filas do Liquid para este perfil. Todas as interfaces usam o mesmo daemon.

queues-cli-help-list = Listar as filas e as contagens observadas.

queues-cli-help-inspect = Consultar as opções configuradas e efetivas sem alterá-las.

queues-cli-help-create = Criar uma fila com uma solicitação que pode ser repetida, sem iniciar tarefas.

queues-cli-help-edit = Editar a configuração com uma revisão explícita.

queues-cli-help-remove = Remover uma fila sem tarefas nem linhas pendentes e preservar os arquivos.

queues-cli-help-assign = Alterar a fila ou a prioridade de uma tarefa parada, preservando o destino.

queues-cli-help-id = UUID canônico da tarefa ou fila indicada.

queues-cli-help-name = Nome da fila, de 1 a 128 bytes em UTF-8.

queues-cli-help-revision = Revisão consultada da fila ou da tarefa. Em caso de conflito, o rascunho é mantido.

queues-cli-help-queue-revision = Revisão consultada da fila de destino.

queues-cli-help-priority = Prioridade de admissão: low, normal ou high. A prioridade não reserva largura de banda.

queues-cli-help-active = Limite de 1 a 64 tarefas ativas. As tarefas que já ocupam uma vaga não são interrompidas.

queues-cli-help-directory = Diretório para novas tarefas aceitas. Os arquivos já aceitos não são movidos.

queues-cli-help-profile = UUID do perfil de transferência usado como base.

queues-cli-help-key = UUID desta solicitação de criação. Mantenha os mesmos parâmetros ao repeti-la.

queues-cli-help-no-directory = Indicar explicitamente que não há diretório, sem herdá-lo.

queues-cli-help-inherit-directory = Voltar a herdar o diretório da configuração de base.

queues-cli-help-global = Remover o vínculo com o perfil e usar a base global.

queues-cli-help-inherit-policy = Herdar os campos da política. A atribuição reaplica a política e mantém o destino.

queues-cli-help-mode = Modo canônico: auto, sequential ou manual. Os valores transmitidos permanecem inalterados.

queues-cli-help-streams = Limite de 1 a 64 fluxos por tarefa. O modo auto mede o paralelismo que oferece ganho.

queues-cli-help-rate = Bytes/s por tarefa. Com 0, a tarefa não tem limite próprio e os limites dos níveis superiores continuam em vigor.

queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept = Fila e prioridade aplicadas à tarefa. O destino foi preservado.

queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie = O estado atual foi consultado, mas a solicitação original continua sem confirmação. Confira a fila e a prioridade antes de aplicar novamente.

queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin = Conexão restabelecida. A seleção foi mantida. Confira o estado atual da tarefa antes de aplicar novamente. A solicitação original continua sem confirmação.

queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to = Conexão restabelecida. O rascunho foi mantido. Confira a fila e salve novamente para reconciliar o estado.

queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before = Revisão do UUID consultada. A fila e a prioridade escolhidas foram mantidas. Confira-as antes de aplicar.

queues-gui-the-job-changed-after-the-read-or-is-still-active-selection = A tarefa mudou após a leitura ou ainda está ativa. A seleção foi mantida. Atualize este UUID quando a tarefa estiver estável, antes de aplicar.

queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept = O registro deste UUID foi removido. A seleção foi mantida, mas nenhuma tarefa executável pode recebê-la.

queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again = A leitura terminou sem resposta confirmada. Atualize este UUID novamente. A fila e a prioridade foram mantidas e nenhuma alteração foi aplicada.

queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an = A prévia não tem diretório. Escolha um destino personalizado ou configure um diretório que possa ser herdado.

queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft = A prévia não corresponde à seleção. Solicite outra prévia. O rascunho foi mantido.

queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy = Fila salva. As tarefas existentes mantêm o destino e a política aplicada.

queues-gui-queue-removed-no-files-were-deleted = Fila removida. Nenhum arquivo foi excluído.

queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to = Use um nome de 1 a 128 bytes, um diretório absoluto de até 4096 bytes e um limite de 1 a 64 tarefas ativas. Para uma política personalizada, indique de 1 a 64 fluxos e uma velocidade inteira em bytes por segundo.

queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was = A fila não está mais disponível. Os campos foram mantidos e nenhuma alteração foi aplicada.

queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri = Revisão e base atualizadas. O nome, a prioridade, o limite, o perfil de transferência e as exceções editadas foram mantidos. Salvar aplica esses campos à revisão atual.

queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept = Lendo a revisão deste UUID. A fila e a prioridade foram mantidas.

queues-gui-edit-queue-and-inheritance = Editar fila e herança

queues-gui-name = Nome

queues-gui-active-job-ceiling-1-64 = Limite de tarefas ativas (1–64)

queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree = A prioridade e o limite afetam as próximas admissões. As tarefas ativas não são interrompidas. O diretório e a política afetam apenas novas tarefas aceitas ou uma reaplicação explícita.

queues-gui-reusable-transfer-profile = Perfil de transferência reutilizável

queues-gui-no-recipe-global-base = Sem perfil de transferência: usar a base global

queues-gui-save-queue = Salvar fila

queues-gui-back = Voltar

queues-gui-refresh-revision-and-base-keep-fields = Atualizar revisão e base, mantendo os campos

queues-gui-admission-priority = Prioridade de admissão

queues-gui-queues = Filas

queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture = Grupos neste perfil do daemon. O limite global continua em vigor. As capturas mantêm as opções aplicadas, mesmo que a fila seja editada depois.

queues-gui-waiting-for-daemon-confirmation-draft-kept = Aguardando confirmação do daemon. O rascunho foi mantido.

queues-gui-remove-queue = Remover fila

queues-gui-confirm-removal = Confirmar remoção

queues-gui-queue-changed-review-it-again-before-removal = A fila mudou. Revise-a novamente antes de removê-la.

queues-gui-new-queue = Nova fila

queues-gui-back-to-links = Voltar a Links

queues-gui-back-to-downloads = Voltar a Downloads

queues-gui-transfer-profiles = Perfis de transferência…

queues-gui-no-own-cap-aggregate-ceilings-still-apply = Sem limite próprio. Os limites compartilhados continuam em vigor

queues-gui-no-default-directory = Sem diretório padrão

queues-gui-edit-queue = Editar fila

queues-gui-apply-to-job = Aplicar à tarefa

queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before = A revisão da tarefa mudou ou não está confirmada. Atualize este UUID antes de aplicar. A seleção foi mantida.

queues-gui-refresh-job-revision-keep-selection = Atualizar revisão da tarefa e manter a seleção

queues-gui-replace-directories-of-all-pending-entries = Substituir os diretórios de TODAS as entradas pendentes

queues-gui-keep-every-pending-destination = Manter todos os destinos pendentes

queues-gui-destination-inherit-queue-directory = Destino: herdar diretório da fila

queues-gui-destination-custom-path = Destino: caminho personalizado

queues-gui-review-selection-in-links = Revisar seleção em Links

queues-gui-use-when-adding = Usar ao adicionar

queues-gui-general-with-explicit-options = General com opções explícitas

queues-gui-row = { $name } · { $active } ativas · { $waiting } aguardando · { $held } retidas

queues-gui-details = { $name } r{ $revision } · limite de tarefas ativas: { $active } · prioridade da fila: { $priority }

queues-gui-effective-policy = { $origin } · { $mode } · até { $streams } fluxos

queues-gui-rate = Velocidade efetiva do perfil de transferência por tarefa: { $rate }

queues-gui-directory-value = Diretório: { $directory }

queues-gui-remove-confirmation = Remover a fila «{ $name }» r{ $revision }. Só é permitido se nenhuma tarefa a utilizar. Nenhum arquivo será excluído.

queues-gui-assignment-scope = Aplicar à tarefa «{ $name }». O limite compartilhado da nova fila será aplicado na próxima transferência. A política, as origens e o destino permanecem como estão.

queues-gui-observation-unavailable = Não há dados atuais de Filas. As alterações locais foram mantidas. Aguarde uma leitura válida do daemon antes de aplicá-las.

queues-gui-observation-last-known = Últimas filas e configurações de transferência conhecidas. As alterações locais foram mantidas. Aguarde dados atualizados do daemon antes de aplicá-las.

queues-tui-input-too-long-or-contains-controls = Entrada longa demais ou com caracteres de controle

queues-tui-revision-refreshed-visible-fields-are-kept-save = Revisão atualizada. Os campos editados foram mantidos. Confira-os e salve para aplicar.

queues-tui-check-name-low-normal-high-priority-jobs1 = Confira o nome, a prioridade low/normal/high, o limite de 1 a 64 tarefas ativas, o diretório e o perfil inherit/custom com modo, fluxos e velocidade válidos.

queues-tui-n-new-e-edit-v-sources-p = n Nova  e Editar  v Origens  p Perfis
    x Remover  Ctrl+D Padrões  d Downloads

queues-tui-tab-fields-save-revision-enter-apply-esc = Tab Campos/Salvar/Revisão  Enter Aplicar
    Esc Voltar  Ctrl+U Limpar

queues-tui-x-confirm-removal-esc-enter-back = x Confirmar remoção  Esc/Enter Voltar

queues-tui-up-down-scroll-esc-back = Cima/Baixo Rolar  Esc Voltar

queues-tui-daemon-supplied-no-field-sources-refresh = O daemon não informou a origem dos campos. Atualize.

queues-tui-admission-priority-not-bandwidth = Prioridade de admissão, sem alocação de largura de banda.

queues-tui-waiting = aguardando

queues-tui-waiting-for-daemon-queues = Aguardando as filas do daemon...

queues-tui-remove-configuration-only-reassign-jobs-first-if = Remover apenas a configuração. Se ainda houver tarefas, atribua-as a outra fila antes. A fila General é preservada.

queues-tui-profile-unavailable = Perfil indisponível

queues-tui-selected-profile = Perfil selecionado

queues-tui-arrows-cycle-none-uses-global-defaults = Use as setas para alternar. Com none, são usados os padrões globais.

queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new = Prioridade/limite: próximas admissões.
    Diretório/política: novas tarefas aceitas.
    As tarefas ativas continuam. inherit=perfil de transferência.

queues-tui-waiting-for-confirmation = Aguardando confirmação...

queues-tui-queue = Fila

queues-tui-unavailable = indisponível

queues-tui-priority = Prioridade

queues-tui-policy = Política

queues-tui-inherit-queue-values = Herdar valores da fila

queues-tui-use-form-policy = Usar política do formulário

queues-tui-keep-applied-policy = Manter política aplicada

queues-tui-directories = Diretórios

queues-tui-replace-all-pending-directories = Substituir TODOS os diretórios pendentes

queues-tui-keep-every-pending-destination = Manter todos os destinos pendentes

queues-tui-destination = Destino

queues-tui-field-name-in-inherited-directory = Campo = nome no diretório herdado

queues-tui-explicit-form-path = Caminho explícito do formulário

queues-tui-destination-and-file-are-preserved = O destino e o arquivo são preservados

queues-tui-accept-preview = [ Aceitar prévia ]

queues-tui-apply = [ Aplicar ]

queues-tui-preview = [ Prévia ]

queues-tui-refresh-revisions-keep-options = [ Atualizar revisões e manter opções ]

queues-tui-explicit-general-no-inheritance = [ General explícita, sem herança ]

queues-tui-pending-options-confirm-afterward = Opções pendentes. Confirme em seguida.

queues-tui-local-capture-choosing-queue-does-not-create = Captura local. Escolher a fila não cria a captura.

queues-tui-new-download-choosing-queue-does-not-add = Novo download. Escolher a fila não adiciona o download.

queues-tui-preview-to-see-resolved-values-and-sources = Consulte a prévia para ver os valores efetivos e suas origens.

queues-tui-custom = Personalizado

queues-tui-every-pending-destination-is-kept = Todos os destinos pendentes são preservados

queues-tui-no-inheritable-directory = Sem diretório para herdar

queues-tui-enter-accept-v-sources-per-field = Enter Aceitar · v Origens por campo

queues-tui-esc-then-o-preview-apply-reset = Esc e depois O: prévia de Aplicar/Redefinir

queues-tui-arrows-space-changes-tab-selects-action = Setas/Espaço Alterar · Tab Selecionar ação

queues-tui-confirmed = Comprovante confirmado.

queues-tui-observation-required = Não há uma observação atual válida. Mantenha o rascunho e aguarde a lista do daemon antes de atualizar a revisão.

queues-tui-catalog-current = Lista atual do daemon.

queues-tui-catalog-last-known = Última lista conhecida. As revisões não foram atualizadas.

queues-tui-catalog-unavailable = Lista indisponível. Aguarde o daemon.

queues-tui-list-row = { $name }  { $active }/{ $limit }  { $waiting } aguardando

queues-tui-global = Global

queues-tui-field-name = Nome

queues-tui-field-priority = Prioridade low/normal/high

queues-tui-field-active = Tarefas ativas 1..64

queues-tui-field-directory = Diretório: inherit/none/caminho

queues-tui-field-policy = Política inherit/custom

queues-tui-field-mode = Modo: inherit/auto/sequential/manual

queues-tui-field-streams = Fluxos: inherit/1..64

queues-tui-field-rate = Velocidade da tarefa: inherit/0=sem limite próprio

queues-tui-field-profile = Perfil none/UUID (setas)

queues-tui-save = [ Salvar ]

queues-tui-refresh-revision = [ Atualizar revisão e manter os campos ]

queues-tui-refresh-timeout = O tempo de atualização do registro esgotou. Mantenha a seleção e atualize este UUID novamente.

queues-tui-record-retired = Registro removido. Mantenha a seleção editada e confira o comprovante na Biblioteca. A atribuição está desativada.

queues-tui-refresh-mismatch = A atualização do registro não corresponde ao UUID e à revisão consultados. Mantenha a seleção e atualize novamente.

queues-tui-original-unproven = O estado atual foi consultado, mas a aceitação original não foi comprovada. Revise antes de aplicar novamente.

queues-tui-preview-mismatch = A identidade da prévia é inesperada. Atualize os dados e solicite outra prévia.

queues-tui-technical-error = Não foi possível concluir a operação. Mantenha as alterações e consulte o estado antes de tentar novamente. Detalhe técnico, possivelmente abreviado: { $detail }

queues-tui-diagnostic-title = Diagnóstico da operação. Rascunho mantido

queues-tui-diagnostic-help = Cima/Baixo Rolar · v/Esc/Enter Voltar sem aplicar

queues-tui-diagnostic-open = v Ver diagnóstico completo e manter as alterações

queues-common-aggregate = Velocidade compartilhada da fila: { $rate }

queues-common-no-queue-cap = Sem limite da fila

queues-common-rate-entry-error = Limite da fila: informe um número inteiro de 0 a 1099511627776 B/s. Use 0 para remover o limite compartilhado.

queues-common-invalid-rate = A velocidade compartilhada da fila é inválida. Informe de 1 a 1099511627776 B/s ou remova o limite. ({ $code })

queues-common-rate-field = Limite da fila (B/s, 0 = sem limite)

queues-common-rate-scope = Todos os downloads HTTP ativos desta fila compartilham este limite. Os outros limites continuam em vigor.

queues-cli-help-aggregate-rate = Limite compartilhado de dados HTTP para esta fila em bytes/s. Use 0 para removê-lo. Aplica-se às transferências atuais e futuras.
