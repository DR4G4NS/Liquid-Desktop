## Configuration. Missing translations use the English catalog.

configuration-common-conflict = A configuração mudou. Atualize a revisão e solicite outra prévia antes de aplicar. O rascunho foi mantido. Código: { $code }

configuration-common-preview-required = Solicite ao daemon uma prévia desta mesma alteração e revise-a antes de aplicar. Código: { $code }

configuration-common-profile-unavailable = O perfil não está mais disponível. Mantenha o rascunho e consulte os perfis atuais antes de escolher outro. Código: { $code }

configuration-common-profile-in-use = Há filas que usam este perfil. Escolha outro perfil de transferência para essas filas antes de removê-lo. Código: { $code }

configuration-common-profile-capacity = O limite de perfis ou de histórico foi atingido. Confira os registros mantidos antes de criar outra solicitação. Código: { $code }

configuration-common-invalid-profile = Use um nome de 1 a 128 bytes, sem caracteres de controle, e opções válidas para cada campo. Código: { $code }

configuration-common-directory = Verifique o diretório. Ele precisa existir e ter um caminho absoluto de até 512 bytes. Para herdar o destino, a cadeia selecionada precisa definir um diretório. Código: { $code }

configuration-common-no-parent = Os padrões globais não têm nível superior. Defina um valor explícito. Perfis e filas podem herdá-lo. Código: { $code }

configuration-common-job-busy = Pause a tarefa e aguarde a conclusão das gravações pendentes antes de alterar as opções. Código: { $code }

configuration-common-destination-started = Esta transferência já tem um destino. Mantenha-o ou crie outra solicitação para baixar o conteúdo em outro arquivo. Código: { $code }

configuration-cli-directory = Diretório: { $value } ({ $origin })

configuration-cli-input = { $message } Revise os argumentos e tente novamente. Código: { $code }

configuration-cli-invalid-directory = Diretório inválido

configuration-cli-invalid-destination = Destino inválido

configuration-cli-profile-unavailable = Perfil de transferência indisponível

configuration-cli-no-parent = Os padrões globais não têm nível superior

configuration-gui-another-draft-is-kept-and-shown-with-its-name-and = Há outro rascunho salvo, identificado pelo nome e pelo ID exibidos. Salve-o ou descarte-o explicitamente antes de abrir Perfis.

configuration-gui-apply-mismatch = A resposta não corresponde à tarefa e à revisão da solicitação de aplicação. A alteração não foi confirmada. Mantenha o rascunho e consulte este UUID.

configuration-gui-apply-this-preview = Aplicar esta prévia

configuration-gui-back = Voltar

configuration-gui-back-keep-edit = Voltar e manter as alterações

configuration-gui-check-custom-fields-and-the-absolute-directory-inherit-differs-from = Confira os campos personalizados e o diretório absoluto. Herdar e definir explicitamente a ausência de limite ou diretório próprio são opções diferentes.

configuration-gui-configuration-saved-options-already-applied-to-jobs-and-batches-are = Configuração salva. As tarefas e os lotes mantêm as opções já aplicadas.

configuration-gui-confirm-removal = Confirmar remoção

configuration-gui-continue-editing = Continuar editando

configuration-gui-daemon-preview = Prévia do daemon

configuration-gui-discard-local-edit = Descartar alterações locais

configuration-gui-draft-changed-request-a-new-preview = O rascunho mudou. Solicite uma nova prévia.

configuration-gui-draft-defaults = Padrões globais de transferência r{ $revision }

configuration-gui-draft-profile = Perfil de transferência «{ $name }» · { $identity }

configuration-gui-edit-profile = Editar perfil

configuration-gui-edit-transfer-profile = Editar perfil de transferência

configuration-gui-effective-job-options = Opções efetivas da tarefa

configuration-gui-finish-the-current-form-or-go-back-before-opening-another = Conclua o formulário atual ou volte antes de abrir outra configuração. Os valores foram mantidos.

configuration-gui-global-transfer-defaults = Padrões globais de transferência

configuration-gui-invalid-options = Use números inteiros. São permitidos de 1 a 64 fluxos e velocidades de até 1 TiB/s, expressas em bytes/s. Deixar em branco ou usar 0 remove explicitamente o limite próprio. Herdar usa o nível superior.

configuration-gui-job-changed-draft-kept-refresh-this-uuid-revision-before-applying = A tarefa mudou. O rascunho foi mantido. Atualize a revisão deste UUID antes de aplicar.

configuration-gui-job-identity = { $name } · { $id } r{ $revision }

configuration-gui-keep = Manter

configuration-gui-keep-preserves-value-and-origin-reset-takes-the-current-chain = Manter preserva o valor e sua origem. Redefinir usa a cadeia atual. Personalizar cria uma exceção. Confira a prévia do daemon antes de aplicar.

configuration-gui-new = novo

configuration-gui-new-profile = Novo perfil

configuration-gui-no-own-cap = Sem limite próprio

configuration-gui-options-applied-with-revision-and-provenance-execution-was-not-restart = Opções aplicadas com registro da revisão e da origem. A execução não foi reiniciada.

configuration-gui-preview-effective-options = Ver prévia das opções efetivas

configuration-gui-preview-mismatch = A prévia não corresponde ao UUID e à revisão selecionados. Mantenha os campos e solicite outra prévia.

configuration-gui-preview-policy = { $mode } · até { $streams } fluxos · { $rate }

configuration-gui-profile-identity = { $id } r{ $revision }

configuration-gui-profile-is-no-longer-available-fields-are-kept-no-change = O perfil não está mais disponível. Os campos foram mantidos e nenhuma alteração foi aplicada.

configuration-gui-profile-mode = { $mode } · até { $streams } fluxos

configuration-gui-profile-summary = { $name } r{ $revision } · { $origins }

configuration-gui-profiles = Perfis

configuration-gui-proposed-destination = Destino proposto: { $destination } · { $origin }

configuration-gui-reading-this-uuid-revision-edited-fields-are-kept = Lendo a revisão deste UUID. Os campos editados foram mantidos.

configuration-gui-refresh-revision-and-base-keep-fields = Atualizar revisão e base, mantendo os campos

configuration-gui-remove-confirmation = Remover o perfil «{ $name }» r{ $revision }. A remoção é recusada se alguma fila o utilizar. Arquivos e tarefas são preservados.

configuration-gui-remove-profile-2 = Remover perfil…

configuration-gui-reply-mismatch = A resposta não corresponde a esta alteração de configuração. Mantenha o rascunho e confira a revisão antes de tentar novamente.

configuration-gui-revision-and-base-refreshed-name-keep-inherit-customize-choices-and = Revisão e base atualizadas. O nome, as escolhas de Manter/Herdar/Personalizar e seus valores foram preservados. Confira-os antes de salvar ou solicitar outra prévia.

configuration-gui-revision-inspected-keep-inherit-customize-and-values-are-kept-request = Revisão consultada. As escolhas de Manter/Herdar/Personalizar e seus valores foram mantidos. Solicite outra prévia antes de aplicar.

configuration-gui-save-configuration = Salvar configuração

configuration-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid = A leitura terminou sem resposta confirmada. Consulte este UUID novamente. Os campos foram mantidos e nenhuma alteração foi aplicada.

configuration-gui-the-read-was-superseded-by-a-newer-change-fields-are = Uma alteração mais recente substituiu a leitura. Os campos foram mantidos. Atualize este UUID antes de aplicar.

configuration-gui-these-are-recipes-within-the-daemon-profile-they-do-not = Estas configurações reutilizáveis pertencem ao perfil do daemon. Elas não criam processos nem contas. Alterá-las ou mudar os padrões globais preserva as opções de tarefas e lotes já aceitos.

configuration-gui-this-uuid-was-retired-draft-kept-no-executable-job-can = O registro deste UUID foi removido. O rascunho foi mantido, mas não há uma tarefa executável que possa receber estas opções.

configuration-gui-transfer-profile-name = Nome do perfil de transferência

configuration-gui-transfer-profiles = Perfis de transferência

configuration-gui-use-a-1-128-byte-name-without-controls-and-valid = Use campos válidos e um nome de 1 a 128 bytes sem caracteres de controle.

configuration-gui-waiting-for-confirmation-the-form-is-kept = Aguardando confirmação. O formulário foi mantido.

configuration-tui-n-new-e-edit-v-sources-x = n Novo  e Editar  v Origens  x Remover
    Esc Configurações  q Sair

configuration-tui-tab-save-refresh-discard-enter-choose-esc = Tab Salvar/Atualizar/Descartar  Enter Escolher
    Esc Manter e voltar às Configurações

configuration-tui-x-confirm-removal-esc-keep = x Confirmar remoção  Esc Manter

configuration-tui-up-down-scroll-esc-back = Cima/Baixo Rolar  Esc Voltar

configuration-tui-n-new-e-edit-v-sources-x-2 = n Novo  e Editar  v Origens  x Remover
    d Padrões  Esc Filas  q Sair

configuration-tui-tab-fields-save-revision-enter-apply-inherit = Tab Campos/Salvar/Revisão  Enter Aplicar
    inherit=nível superior  0=ilimitado  Esc Voltar

configuration-tui-x-confirm-removal-esc-back = x Confirmar remoção  Esc Voltar

configuration-tui-transfer-profiles = Perfis de transferência

configuration-tui-transfer-defaults = Padrões de transferência

configuration-tui-transfer-profile = Perfil de transferência

configuration-tui-save = [ Salvar ]

configuration-tui-refresh-revision-keep-fields = [ Atualizar revisão e manter os campos ]

configuration-tui-discard-edits-reload-observed = [ Descartar alterações e recarregar valores consultados ]

configuration-tui-discard-edit-return-to-list = [ Descartar alterações e voltar à lista ]

configuration-tui-a-apply-preview-esc-edit-up-down = a Aplicar prévia  Esc Editar
    Cima/Baixo Rolar

configuration-tui-tab-fields-preview-revision-enter-choose-keep = Tab Campos/Prévia/Revisão  Enter Escolher
    keep=valor aplicado  inherit=perfil de transferência  Esc Voltar

configuration-tui-apply-selected-fields-only = Aplicar apenas os campos selecionados:

configuration-tui-input-invalid = A entrada é longa demais ou contém caracteres de controle. Mantenha o rascunho e corrija o campo.

configuration-tui-fields-invalid = Use inherit ou indique o modo, de 1 a 64 fluxos ou uma velocidade a partir de 0. Para o diretório, use inherit, none ou um caminho absoluto. Corrija os campos.

configuration-tui-defaults-cannot-inherit = Os padrões globais não podem ser herdados. Indique explicitamente o modo, os fluxos, a velocidade e o diretório.

configuration-tui-profile-invalid = Use um nome de 1 a 128 bytes e campos válidos. O rascunho foi mantido.

configuration-tui-preview-identity = A identidade da prévia é inesperada. Atualize os dados e solicite outra prévia.

configuration-tui-refresh-timeout = O tempo de atualização do registro esgotou. Mantenha as alterações propostas e atualize este UUID novamente.

configuration-tui-retired = Registro removido. Mantenha as alterações propostas e consulte o comprovante na Biblioteca. A opção Aplicar está desativada.

configuration-tui-refresh-identity = O registro atualizado não corresponde ao UUID e à revisão consultados. Mantenha as alterações propostas e atualize novamente.

configuration-tui-acceptance-unproven = O estado atual foi consultado, mas a aceitação original não foi comprovada. Solicite outra prévia antes de aplicar.

configuration-tui-patch-invalid = Use keep, inherit ou um valor. Para o diretório, use keep, inherit:nome ou um caminho absoluto. Corrija os campos.

configuration-tui-inspection-technical = Não foi possível ler o registro. Mantenha o rascunho e atualize este UUID. Detalhe técnico, possivelmente abreviado: { $detail }

configuration-tui-caps-stay = 0 = sem limite próprio da tarefa. Os limites global, de host e de fila continuam em vigor.

configuration-tui-job-options-scope = Diretório: geração 0, sem artefatos. Os limites continuam em vigor.

configuration-tui-default-mode = Modo

configuration-tui-default-streams = Fluxos

configuration-tui-default-rate = Velocidade da tarefa (0=sem limite próprio)

configuration-tui-default-directory = Diretório: none/caminho

configuration-tui-profile-name = Nome

configuration-tui-profile-mode = Modo: inherit/auto/sequential/manual

configuration-tui-profile-streams = Fluxos: inherit/1..64

configuration-tui-profile-rate = Velocidade: inherit/0..

configuration-tui-profile-directory = Diretório: inherit/none/caminho

configuration-tui-patch-mode = Modo: keep/inherit/valor

configuration-tui-patch-streams = Fluxos: keep/inherit/1..64

configuration-tui-patch-rate = Velocidade: keep/inherit/0..

configuration-tui-patch-directory = Diretório: keep/inherit:nome/caminho

configuration-tui-editor-revision = { $target } r{ $revision }

configuration-tui-record-revision = { $id } r{ $revision }

configuration-tui-policy-summary = { $mode } / { $streams } / { $rate }

configuration-tui-inspected-directory = Diretório: { $directory }

configuration-tui-no-directory = nenhum

configuration-tui-profile-row = { $name } r{ $revision }

configuration-tui-remove-confirmation = { $name }
    { $id } r{ $revision }
    Apenas o perfil de transferência. Reatribua as filas que o utilizam.

configuration-tui-preview-fields = [ Ver prévia dos campos selecionados ]

configuration-tui-preview-destination = Destino: { $destination }

configuration-tui-waiting = Aguardando confirmação...

pc-term-status = { $phase } / r{ $revision } / época { $epoch }

pc-term-cohort = Grupo: { $total } · Pendentes: { $pending } · Pausadas: { $paused }

pc-term-settled = Retomadas: { $continued } · Ignoradas: { $skipped }

pc-term-intent = Solicitação: { $action } { $id }

pc-term-refreshed = Estado atualizado.

pc-term-confirmed = Operação confirmada. Confira as tarefas ignoradas antes de retomá-las individualmente.

pc-term-indeterminate = Resultado não confirmado. F5 consulta o comprovante exato sem repetir a solicitação.

pc-term-await-barrier = Pausa em andamento. Aguardando a conclusão das gravações e publicações pendentes.

pc-term-await-receipt = Aguardando o comprovante do daemon.

pc-term-discarded = Acompanhamento descartado. A operação do daemon não foi repetida nem cancelada. Consulte o estado antes de executar outra ação.

pc-term-refresh-first = Confira o resultado pendente e atualize o estado antes de alterar o perfil.

pc-term-wait-barrier = Aguarde a conclusão das operações pendentes antes de continuar.

pc-term-wait-ack = Aguardando o comprovante do daemon. A conclusão das operações pendentes ainda não foi confirmada.

pc-term-title = Liquid | Controle do perfil

pc-term-unavailable = Estado indisponível. Atualize.

pc-term-schedule-review = O agendamento precisa de revisão. A aceitação de novas tarefas está bloqueada. Use Esc e depois F7 para revisar ou desativar. O controle manual do perfil pode continuar aberto.

pc-term-stale = Última observação. Atualize antes de agir.

pc-term-held = As tarefas mantidas em espera e as pausas individuais permanecem como foram definidas.

pc-term-may-skip = Ao continuar, as tarefas que precisam de intervenção podem ser ignoradas.

pc-term-pause = Pausar as transferências do perfil

pc-term-continue = Retomar o grupo e voltar a aceitar tarefas

pc-term-refresh = Atualizar e reconciliar

pc-term-discard = Descartar solicitação não confirmada

pc-term-footer = Tab/Setas Ação  Enter Aplicar  F5 Atualizar
    Esc Voltar  PageUp/PageDown Informações

pc-term-help = Pausar as transferências de todo o perfil e retomar o grupo de tarefas recuperáveis.

pc-term-help-show = Mostrar a aceitação de tarefas, a conclusão das operações pendentes e o resultado da última ação no perfil.

pc-term-help-pause = Pausar as transferências ativas e bloquear novos inícios. As tarefas mantidas em espera permanecem como estão.

pc-term-help-continue = Voltar a aceitar tarefas e retomar apenas as tarefas recuperáveis do grupo pausado.

pc-term-help-request-id = UUID desta solicitação. Se a resposta for perdida, preserve também --revision.

pc-term-help-revision = Revisão consultada do controle do perfil. Se omitida, será lida uma vez.

pc-term-unexpected = Resposta inesperada do controle do perfil. Atualize o estado antes de agir.

pc-term-reconcile = Consulte profile-control show e preserve estes argumentos:

pc-term-unconfirmed = Operação no perfil não confirmada.

pc-term-keep-paused = Manter pausa manual

pc-term-keep-paused-scope = Esta pausa passará a ser manual. As transferências continuarão pausadas quando a próxima janela do agendamento começar.

browser-settings-title = Integração com o navegador

browser-settings-description = Instalação do host e perfil vinculado

browser-gui-keyboard = Tab alterna entre as ações · F5 atualiza · Esc volta às Configurações

browser-tui-help = F5 Atualizar · Cima/Baixo Rolar · Esc Voltar

browser-cli-help-status = Verificar a instalação local do host sem iniciar o daemon.

browser-status-loading = Verificando a instalação…

browser-status-idle = Selecione Atualizar para verificar a instalação local.

browser-status-refresh = Atualizar

browser-phase-unsupported = O diagnóstico do host não está disponível nesta plataforma.

browser-phase-absent = O host do Liquid não está instalado para este usuário.

browser-phase-partial = A instalação do host está incompleta.

browser-phase-installed = Os arquivos de instalação do host foram verificados.

browser-phase-conflict = Há arquivos em conflito na instalação do host.

browser-phase-removing = A remoção do host está pendente.

browser-role-executable = Executável do host

browser-role-chromium = Manifesto do Chromium

browser-role-firefox = Manifesto do Firefox

browser-role-binding = Vínculo com o perfil

browser-state-missing = ausente

browser-state-owned = verificado

browser-state-foreign = fora desta instalação

browser-state-modified = modificado

browser-artifact-line = { $role } · { $state }

browser-profile-matches = O host está vinculado ao perfil atual.

browser-profile-differs = O host está vinculado a outro perfil.

browser-environment-matches = O host usa o diretório de dados atual.

browser-environment-differs = O host usa outro diretório de dados.

browser-next-absent = Revise os caminhos e as permissões com liquid-native-install plan.

browser-next-partial = Execute liquid-native-install doctor antes de reparar a instalação usando o ID dela.

browser-next-installed = Abra a extensão no navegador vinculado para testar a conexão.

browser-next-conflict = Execute liquid-native-install doctor para identificar o arquivo em conflito.

browser-next-removing = Execute liquid-native-install doctor e conclua a remoção usando o ID original da instalação.

browser-error-busy = Há uma operação em andamento. Atualize quando ela terminar.

browser-error-profile = Selecione um perfil válido do Liquid.

browser-error-installation = Não foi possível validar o registro da instalação. Consulte o diagnóstico de liquid-native-install doctor.

browser-error-permission = O acesso à instalação foi negado. Verifique as permissões do seu usuário.

browser-error-unavailable = O diagnóstico local não está disponível. Tente atualizar novamente.

browser-status-last = Última verificação bem-sucedida

browser-settings-local-group = Configurações locais

browser-setup-plan = Revisar instalação

browser-setup-apply = Confirmar instalação

browser-setup-review-removal = Revisar remoção

browser-setup-remove = Confirmar remoção

browser-setup-intake = Diretório de destino dos links do navegador

browser-setup-cancel = Descartar

browser-setup-unsupported = Para registrar o host pelo Liquid, é preciso ter um instalador compatível com esta plataforma.

browser-setup-invalid-profile = Selecione um perfil válido antes de preparar o registro.

browser-setup-invalid-directory = Escolha o caminho absoluto de um diretório existente.

browser-setup-host-missing = Instale liquid-native-host no mesmo diretório do executável do Liquid e revise a instalação novamente.

browser-setup-busy = Há uma operação de registro em andamento. Aguarde a conclusão e atualize o estado.

browser-setup-changed = Verifique o perfil, os arquivos e o diagnóstico do host. Revise uma nova prévia antes de confirmar.

browser-setup-unavailable = Não foi possível registrar o host para este usuário. Verifique as permissões e atualize o estado.

browser-setup-receive = O perfil { $profile } receberá os links em { $path }.

browser-setup-targets = Arquivos que o Liquid registrará para este usuário

browser-setup-path = { $path }

browser-setup-review-apply = Confirme para registrar o host e seus dois manifestos nos caminhos indicados.

browser-setup-plan-id = Hash do plano: { $id }

browser-setup-review-remove = Confirme a remoção dos quatro arquivos gerenciados da instalação { $id }. As tarefas e os downloads serão preservados.

browser-setup-installed = Host registrado. Abra a extensão no navegador para verificar a conexão.

browser-setup-removed = O registro do host foi removido para este usuário.
