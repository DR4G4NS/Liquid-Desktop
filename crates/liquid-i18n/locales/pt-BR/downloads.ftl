downloads-link-archive-file = Cole o link direto do arquivo ou escolha um arquivo da coleção em Links.
downloads-link-gofile = Copie o link de download direto do arquivo no GoFile e cole aqui.
downloads-link-onefichier = Aguarde ou conclua a verificação no 1fichier e cole o link de download.
downloads-gui-other = Mais opções
downloads-link-invalid = Cole o link completo do arquivo.
downloads-link-single = Use o link público de um único arquivo sem senha.
downloads-link-mega-key = Copie o link completo do MEGA, incluindo a chave após #.
downloads-link-private = Abra o link no navegador e verifique se pode baixar sem fazer login.
downloads-link-quota = O site limitou os downloads. Tente mais tarde.
downloads-link-temporary = O MEGA está indisponível. Tente mais tarde.
downloads-link-integrity = O arquivo não corresponde ao link do MEGA. Confira o link e baixe de novo.
## Downloads. Missing translations use the English catalog.

downloads-section-downloads = Downloads

downloads-section-links = Links

downloads-section-queues = Filas

downloads-section-automations = Automações

downloads-section-settings = Configurações

downloads-section-library = Biblioteca

downloads-state-held = Salvo na fila

downloads-state-queued = Na fila

downloads-state-transferring = Baixando

downloads-state-pausing = Pausando

downloads-state-paused = Pausado

downloads-state-cancelling = Cancelando

downloads-state-finalizing = Finalizando

downloads-state-completed = Concluído

downloads-state-cancelled = Cancelado

downloads-state-failed = Falhou

downloads-state-interrupted = Interrompido

downloads-control-start = Iniciar

downloads-control-pause = Pausar

downloads-control-resume = Retomar

downloads-control-retry = Tentar novamente

downloads-control-cancel = Cancelar

downloads-control-renew-source = Renovar origem

downloads-control-replace-source = Substituir origem

downloads-control-set-policy = Aplicar política

downloads-control-set-mirrors = Aplicar espelhos

downloads-control-set-job-queue = Atribuir fila

downloads-control-apply-job-options = Aplicar opções

downloads-phase-awaiting-ack = Aguardando confirmação de recebimento

downloads-phase-awaiting-barrier = Aguardando a persistência das gravações

downloads-phase-indeterminate = Resultado não confirmado. Examine o estado atual.

downloads-phase-settled = Estado confirmado

downloads-phase-rejected = Solicitação rejeitada

downloads-phase-reconciled = Estado examinado. A admissão original não foi comprovada.

downloads-mode-auto = Automático

downloads-mode-sequential = Sequencial

downloads-mode-manual = Manual

downloads-verification-not-requested = Sem referência externa de verificação

downloads-verification-pending = Comparação SHA-256 pendente

downloads-verification-matched = Corresponde à referência fornecida

downloads-verification-mismatch = Não corresponde à referência fornecida

downloads-reason-abbreviated = Detalhe público da métrica abreviado. O registro privado foi mantido.

downloads-reason-sequential = Um fluxo durante a inicialização ou transferência sequencial

downloads-reason-measuring = Medindo antes de aumentar os fluxos

downloads-reason-exploring = Testando mais fluxos. O aumento só será mantido se houver ganho medido.

downloads-reason-gain-confirmed = Mais fluxos melhoraram a taxa em duas janelas de medição

downloads-reason-no-gain = Redução: mais fluxos não trouxeram ganho mensurável

downloads-reason-errors = Redução devido a erros de transferência

downloads-reason-disk = Aguardando o gravador e seus pontos de verificação

downloads-reason-writer-observed = Espera de gravação detectada. Verificando se persiste.

downloads-reason-rate = Aguardando disponibilidade da taxa de transferência ou o fim de uma restrição do servidor

downloads-reason-resource = Limitação pelos recursos compartilhados disponíveis

downloads-reason-remaining = Restam poucos dados para justificar mais fluxos

downloads-reason-manual = Limite configurado, sujeito aos limites compartilhados

downloads-reason-cooling = Aguardando antes de testar novos aumentos

downloads-reason-unknown = Medições insuficientes

downloads-resume-held = Salvo na fila e aguardando Iniciar. O servidor ainda não foi contatado e nenhum arquivo foi criado.

downloads-resume-candidate = Possível retomada. O motor verificará o arquivo e a versão do servidor antes de reutilizar os bytes.

downloads-resume-unavailable = Nenhum ponto salvo disponível para retomada. Reiniciar do zero exige uma ação explícita.

downloads-error-technical = Detalhe técnico, possivelmente abreviado: { $detail }. Verifique o estado antes de agir novamente.

downloads-cli-field = { $label }: { $value }

downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }

downloads-cli-unknown = desconhecido

downloads-cli-unlimited = Ilimitado

downloads-cli-queue-priority = Fila e prioridade

downloads-cli-applied-policy = Política aplicada

downloads-cli-applied-directory = Diretório aplicado

downloads-cli-destination = Destino

downloads-cli-origin = Origem

downloads-cli-durable-bytes = Bytes gravados em disco

downloads-cli-generation = Geração

downloads-cli-policy = Modo: { $mode } · Limite de fluxos: { $streams } · Limite de velocidade da tarefa: { $rate }

downloads-cli-metrics = Velocidade útil: { $rate } · Fluxos ativos: { $streams } · Tempo restante: { $eta }

downloads-cli-engine-decision = Decisão do motor

downloads-cli-mirrors = Espelhos (reinício do zero, referência SHA-256 mantida)

downloads-cli-verification = Verificação

downloads-cli-reference = SHA-256 de referência informado

downloads-cli-calculated = SHA-256 calculado

downloads-cli-fingerprint-only = Impressão digital local, sem comparação com uma referência.

downloads-cli-no-authenticity = Uma correspondência confirma a igualdade com a referência informada, mas não comprova a autenticidade.

downloads-error-conflict = A tarefa mudou desde a última consulta. Atualize os detalhes e revise a ação antes de enviar outra solicitação. Código: { $code }.

downloads-error-state = Esta ação está indisponível no estado atual. Atualize os detalhes e preserve a solicitação original até conhecer o resultado. Código: { $code }.

downloads-error-not-found = Este registro não está mais disponível. Atualize o catálogo. Esse resultado não cria nem reinicia um download. Código: { $code }.

downloads-error-resume = Ainda não é possível confirmar uma retomada segura. Verifique o estado e quais dados já estão gravados em disco antes de decidir se deseja reiniciar do zero. Código: { $code }.

downloads-error-integrity = A verificação de integridade encontrou uma diferença. Preserve os dados e confira o arquivo e a referência antes de retomar ou reiniciar. Código: { $code }.

downloads-error-resource-unavailable = O servidor não encontrou o arquivo. Confira o link original e use Alterar link para informar o substituto. Código: { $code }.

downloads-error-network = A transferência não pôde continuar. Confira a conexão e o estado confirmado antes de tentar novamente. O progresso exibido não garante que os bytes tenham sido gravados em disco. Código: { $code }.

downloads-error-destination = O destino já existe e não será sobrescrito. Escolha outro destino ou examine o arquivo existente antes de prosseguir. Código: { $code }.

downloads-error-storage = Não foi possível confirmar uma operação de armazenamento. Reinicie o daemon para reconciliar o estado e confira o disco e as permissões antes de retomar. Código: { $code }.

downloads-cli-schedule-review = O agendamento precisa de revisão e novas admissões estão bloqueadas. Use schedule get ou schedule disable. O controle manual do perfil pode continuar disponível.

downloads-cli-control-view = Visão de controle: residentes / registros: { $resident } / { $total } · Ativas: { $active }

downloads-cli-resident-only = Esta lista contém apenas tarefas residentes. Use liquid jobs list para percorrer o catálogo completo.

downloads-cli-empty = Nenhum download. Use liquid add ou liquid tui.

downloads-cli-accepted = Operação aceita.

downloads-cli-all = Todos

downloads-cli-catalog = Catálogo: { $shown } / { $total } · Estado: { $filter } · Fila: { $queue }

downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }

downloads-cli-search = Busca literal

downloads-cli-older = Mais antigos

downloads-cli-newer = Mais recentes

downloads-cli-help-add = Adicionar um download HTTP/HTTPS ao daemon do perfil.

downloads-cli-help-list = Consultar as tarefas residentes e o estado de controle. Use jobs list para percorrer o catálogo.

downloads-cli-help-inspect = Consultar os detalhes e o estado confirmado de uma tarefa pelo UUID.

downloads-cli-help-start = Iniciar explicitamente uma entrada salva na fila.

downloads-cli-help-pause = Solicitar pausa e aguardar a persistência das gravações. O comprovante por si só não confirma o estado Pausado.

downloads-cli-help-resume = Solicitar retomada com nova validação do arquivo e do servidor.

downloads-cli-help-retry = Reiniciar explicitamente do zero.

downloads-cli-help-cancel = Cancelar a tarefa, preservando o material de acordo com o estado.

downloads-cli-help-jobs = Percorrer o catálogo por páginas ou revisar uma ação para revisões específicas de downloads.

downloads-cli-help-jobs-list = Consultar até 32 tarefas por página com filtros, busca e cursores.

downloads-tui-waiting-for-daemon-confirmation = Aguardando confirmação do daemon.

downloads-tui-waiting-for-the-write-barrier-no-final = Aguardando a persistência das gravações. O estado final ainda não foi confirmado.

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = Resultado indeterminado. F5 examina o mesmo UUID. Ainda não repita a ação.

downloads-tui-current-state-inspected-the-original-acceptance-is = Estado atual examinado. A admissão original não foi confirmada.

downloads-tui-add-download = Adicionar download

downloads-tui-details = Detalhes

downloads-tui-recovering-inspection-is-available-wait-before-changing = Recuperação em andamento. Você pode examinar as tarefas. Aguarde antes de alterá-las.

downloads-tui-waiting-for-confirmation = Aguardando confirmação...

downloads-tui-pausing-saving-pending-writes = Pausando e salvando gravações pendentes…

downloads-tui-s-start = s Iniciar

downloads-tui-p-pause = p Pausar

downloads-tui-r-resume = r Retomar

downloads-tui-r-restart = R Reiniciar

downloads-tui-u-change-link = u Alterar link

downloads-tui-o-o-policy = o/O Política

downloads-tui-v-queue = v Fila

downloads-tui-m-mirrors = m Espelhos

downloads-tui-c-cancel = c Cancelar

downloads-tui-the-profile-is-recovering-keep-the-draft = O perfil está em recuperação. Mantenha o rascunho e aguarde. Os registros ainda podem ser examinados.

downloads-tui-the-record-is-retired-keep-the-draft = O registro foi removido do histórico. Mantenha o rascunho e examine o comprovante na biblioteca.

downloads-tui-record-continuity-was-lost-inspect-this-uuid = A continuidade do registro foi perdida. Examine este UUID antes de aplicar alterações.

downloads-tui-inspect-the-pending-action-s-result-first = Examine primeiro o resultado da ação pendente.

downloads-tui-pause-the-job-to-edit-it-mirrors = Pause a tarefa para editá-la. Os espelhos exigem uma referência SHA-256 informada.

downloads-tui-cancellation-is-unavailable-in-this-state = O cancelamento não está disponível neste estado.

downloads-tui-pause-or-stop-the-job-before-changing = Pause ou pare a tarefa antes de alterar o link.

downloads-tui-no-candidate-checkpoint-r-can-restart-from = Nenhum ponto salvo disponível. R pode reiniciar do zero quando o estado permitir.

downloads-tui-action-unavailable-in-this-state-wait-for = Ação indisponível neste estado. Aguarde a confirmação ou examine os detalhes.

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    Redimensione para pelo menos 40×14.
    q: fechar cliente

downloads-tui-filter-queues = Filtrar filas

downloads-tui-apply-options = Aplicar opções

downloads-tui-queue-and-options = Fila e opções

downloads-tui-add-download-2 = Adicionar download

downloads-tui-help = Ajuda

downloads-tui-connected = Conectado

downloads-tui-connecting = Conectando...

downloads-tui-cancel-this-download = Cancelar este download?

downloads-tui-the-transfer-will-stop-the-partial-file = A transferência será interrompida. O arquivo parcial será mantido.

downloads-tui-c-confirm-cancellation-esc-back = c  Confirmar cancelamento     Esc  Voltar

downloads-tui-restart-from-zero = Reiniciar do zero?

downloads-tui-the-previous-partial-file-is-kept = O arquivo parcial anterior será mantido.

downloads-tui-r-confirm-restart-esc-back = R Confirmar reinício  Esc Voltar

downloads-tui-downloads-will-continue-in-the-daemon = As transferências continuarão.

downloads-tui-q-enter-close-client-esc-back = q / Enter  Fechar cliente     Esc  Voltar

downloads-tui-f7-automations-weekly-schedule = F7          Automações: agendamento semanal

downloads-tui-f6-manual-profile-control-in-downloads = F6          Controle manual do perfil em Downloads

downloads-tui-a-add-an-http-https-download = a           Adicionar download HTTP/HTTPS

downloads-tui-settings-keeps-the-current-form = ,           Configurações · Mantém o formulário atual

downloads-tui-literal-name-uuid-search-enter-applies = /           Buscar nome/UUID literal · Enter aplica

downloads-tui-t-state-f-queue-newer-older-f5 = t Estado f Fila [ Mais recentes ] Mais antigos F5 Primeira página

downloads-tui-up-down-select-pageup-pagedown-scroll = Cima/Baixo  Selecionar · PageUp/PageDown rolam a página

downloads-tui-enter-inspect-selection = Enter       Examinar seleção

downloads-tui-c-cancel-selection-with-confirmation = c           Cancelar seleção (com confirmação)

downloads-tui-s-start-a-job-saved-in-queue = s           Iniciar tarefa salva na fila

downloads-tui-p-pause-and-save-pending-writes = p           Pausar e salvar gravações pendentes

downloads-tui-r-resume-after-revalidation = r           Retomar após nova validação

downloads-tui-r-restart-from-zero-confirm = R           Reiniciar do zero (com confirmação)

downloads-tui-u-change-link-and-restart-confirm = u           Alterar link e reiniciar (com confirmação)

downloads-tui-o-m-policy-mirrors = o / m       Política / espelhos

downloads-tui-g-shared-profile-limits = g           Limites compartilhados do perfil

downloads-tui-tab-next-field-in-the-form = Tab         Próximo campo do formulário

downloads-tui-ctrl-u-clear-the-field-being-edited = Ctrl+U      Limpar o campo em edição

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Ctrl+C  Desconectar sem interromper as tarefas

downloads-tui-esc-enter-back = Esc / Enter Voltar

downloads-tui-selected-uuid-outside-page-enter-inspects = O UUID selecionado está fora da página. Enter examina o registro.

downloads-tui-f5-inspect-this-uuid = F5 Examinar este UUID

downloads-tui-awaiting-acknowledgement-durable-barrier = Aguardando confirmação de recebimento/persistência das gravações

downloads-tui-q-ctrl-c-close-client = q / Ctrl+C Fechar cliente

downloads-tui-n-prepare-new-download-esc-keep-receipt = n Preparar novo download
    Esc Manter comprovante e voltar

downloads-tui-search-type-enter-apply-esc-finish-editing = Busca: digitar  Enter: aplicar  Esc: concluir edição

downloads-tui-r-confirm-restart-esc-enter-back = R: confirmar reinício  Esc/Enter: voltar

downloads-tui-c-confirm-cancellation-esc-enter-back = c: confirmar cancelamento  Esc/Enter: voltar

downloads-tui-q-enter-close-client-esc-back-2 = q/Enter: fechar cliente  Esc: voltar

downloads-tui-esc-enter-back-2 = Esc/Enter: voltar

downloads-tui-f5-refresh-h-library-esc-back-q = F5 Atualizar h Biblioteca Backspace/Esc Voltar q Sair

downloads-tui-f6-profile-a-add-l-links-b = F6 Perfil a Adicionar l Links b Filas
    h Biblioteca , Configurações / Buscar g ? q

downloads-tui-schedule-review-disable-f7-blocked = Agendamento: revisar/desativar F7 | bloqueado

downloads-tui-profile-status-pending-f6 = Estado do perfil pendente | F6

downloads-tui-profile-pausing-f6-barriers = Perfil pausando | F6 | aguardando gravações

downloads-tui-profile-paused-f6-queue-waiting = Perfil pausado | F6 | fila em espera

downloads-tui-all = Todos

downloads-tui-unavailable = Indisponível

downloads-tui-loading = Carregando

downloads-tui-error = Erro

downloads-tui-changed-f5 = Alterado: F5

downloads-tui-draft-search-enter-applies = Busca em edição: Enter aplica

downloads-tui-reading-the-daemon-catalog = Carregando downloads…

downloads-tui-f5-retries-no-resident-jobs-does-not = Pressione F5 para atualizar.

downloads-tui-no-rows-in-this-scope = Nenhuma linha nesta seleção.

downloads-tui-review-search-state-queue-or-press-f5 = Confira a busca, o estado e a fila ou pressione F5 para ver a primeira página.

downloads-tui-your-next-download-starts-here = Seu próximo download começa aqui.

downloads-tui-press-a-to-enter-a-url-and = Pressione a para digitar uma URL e o arquivo de destino.

downloads-tui-the-same-queue-is-available-on-the = A mesma fila está disponível no desktop.

downloads-tui-record-retired-f5-refreshes = Registro removido do histórico · F5 atualiza

downloads-tui-wait-review-schedule = Em espera: revisar agendamento

downloads-tui-wait-profile-pause = Em espera: perfil pausado

downloads-tui-name = Nome

downloads-tui-state-received = Estado / recebidos

downloads-tui-state = Estado

downloads-tui-received-total = Recebidos / total

downloads-tui-record-retired = Registro removido

downloads-tui-it-contains-no-executable-job-or-file = Ele não contém tarefas executáveis nem a localização de arquivos.

downloads-tui-h-library-f5-inspect-receipt-esc-back = h Biblioteca  F5 Examinar comprovante  Backspace/Esc Voltar

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5 examina o mesmo UUID novamente. Esc mantém a seleção e volta.

downloads-tui-unknown = desconhecido

downloads-tui-saving-pending-writes-before-confirming-the-pause = Salvando gravações pendentes antes de confirmar a pausa.

downloads-tui-calculated-sha-256 = SHA-256 calculado:

downloads-tui-supplied-reference-sha-256 = SHA-256 de referência informado:

downloads-tui-a-match-does-not-establish-authenticity = A correspondência não comprova a autenticidade.

downloads-tui-local-fingerprint-without-reference-comparison = Impressão digital local, sem comparação com referência.

downloads-tui-public-diagnostic-abbreviated-private-record-retained = Diagnóstico público abreviado. O registro privado foi preservado.

downloads-tui-esc-back = Backspace/Esc: voltar

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = Em recuperação: { $count }

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = Recebidos: { $received } B · Persistidos: { $durable } B

downloads-tui-filter-all = Todos

downloads-tui-page-newer = Mais recentes

downloads-tui-page-older = Mais antigos

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t Estado f Fila [ { $newer } ] { $older } F5

downloads-tui-size-unknown = desconhecido

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = Personalizado

downloads-tui-origin-global = Padrão global herdado

downloads-tui-origin-global-revision = Global r{ $revision }

downloads-tui-origin-profile = Perfil { $id } r{ $revision }

downloads-tui-origin-batch = Lote { $id } r{ $revision }

downloads-tui-origin-queue = Fila herdada { $id } r{ $revision }

downloads-tui-origin-mixed = Origem de cada campo

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = Carregando registro…

downloads-tui-record-unavailable = Registro indisponível nesta visualização.

downloads-tui-loading-record-revision = Carregando revisão do registro…

downloads-tui-record-observation = Última revisão observada do registro

downloads-tui-metrics = { $rate } | { $streams ->
        [one] { $streams } fluxo
       *[other] { $streams } fluxos
    } | Tempo restante { $eta }

downloads-tui-job-id = ID: { $id }

downloads-tui-detail-destination = Destino: { $value }

downloads-tui-detail-source = Origem: { $value }

downloads-tui-detail-received = Recebidos: { $value }

downloads-tui-detail-durable = Bytes persistidos: { $bytes }

downloads-tui-detail-generation = Geração: { $generation }

downloads-tui-priority-low = Baixa

downloads-tui-priority-normal = Normal

downloads-tui-priority-high = Alta

downloads-tui-detail-queue = Fila e prioridade: { $id } / { $priority }

downloads-tui-detail-policy-origin = Política aplicada: { $origin }

downloads-tui-detail-directory-origin = Diretório aplicado: { $origin }

downloads-tui-origin-mode = Modo: { $origin }

downloads-tui-origin-streams = Fluxos: { $origin }

downloads-tui-origin-rate = Taxa: { $origin }

downloads-tui-detail-verification = Verificação: { $value }

downloads-tui-public-technical-message = Detalhe técnico público: { $value }

downloads-tui-public-technical-action = Ação técnica pública: { $value }

downloads-tui-detail-transfer-policy = Modo: { $mode } · Limite: { $ceiling }

downloads-tui-rate-unlimited = sem limite próprio da tarefa (os limites compartilhados se aplicam)

downloads-tui-detail-rate-cap = Limite de velocidade da tarefa: { $rate }

downloads-tui-detail-mirrors = Espelhos (reinício do zero, exigem SHA-256): { $value }

downloads-gui-all-queues = Todas as filas

downloads-gui-alternatives = Alternativas…

downloads-gui-applied-policy = Política aplicada

downloads-gui-back = Voltar

downloads-gui-cancel-confirm = Confirmar cancelamento

downloads-gui-cancel-confirm-label = Confirmar cancelamento do download

downloads-gui-cancel-download = Cancelar download

downloads-gui-catalog-draft = Pressione Enter no campo de busca para aplicar as alterações.

downloads-gui-catalog-pending = Atualizando downloads…

downloads-gui-catalog-stale = O catálogo mudou. Atualize a partir da primeira página. A busca e os detalhes serão mantidos.

downloads-gui-change-link = Alterar link…

downloads-gui-concurrency-label = Decisão de concorrência

downloads-gui-connected = Conectado

downloads-gui-connected-stale = Conectado · Estado desatualizado

downloads-gui-connecting = Conectando…

downloads-gui-control-barrier = Aguardando a persistência das gravações. O estado final ainda não foi confirmado.

downloads-gui-control-indeterminate = Resultado indeterminado. Examine o estado atual antes de tentar novamente.

downloads-gui-control-reconciled = Estado atual examinado. A solicitação original continua sem confirmação.

downloads-gui-destination = Destino

downloads-gui-destination-origin = Origem do destino

downloads-gui-detail-elsewhere = O registro selecionado está fora desta página. Mudar de página não cancela nem remove o registro.

downloads-gui-diagnostic-abbreviated = Diagnóstico público abreviado. O registro privado foi preservado.

downloads-gui-durable-label = Persistido em disco

downloads-gui-empty-help = Altere o filtro ou a busca e atualize, ou adicione um link acima.

downloads-gui-empty-title = Nenhum download nestes resultados

downloads-gui-eta-label = Tempo restante estimado

downloads-gui-eta-unavailable = Sem estimativa confiável

downloads-gui-expected-sha256 = Referência SHA-256 informada

downloads-gui-field-options = Opções efetivas por campo…

downloads-gui-filter-by-queue = Filtrar downloads por fila

downloads-gui-filter-by-state = Filtrar downloads por estado

downloads-gui-inspect-by-id = Detalhes por UUID

downloads-gui-inspected-id = UUID examinado

downloads-gui-inspection-not-observed = Este UUID não aparece na observação de controle. Atualize para examinar o registro. A ausência não comprova sua remoção.

downloads-gui-inspection-unconfirmed = Os detalhes não foram confirmados

downloads-gui-list-keyboard = Use as setas para percorrer as linhas. Espaço marca ou desmarca um download. Você também pode usar o botão Marcar de cada linha e escolher uma ação para revisá-la. Enter abre o resumo. S inicia uma tarefa salva, P pausa, R retoma e Shift+R abre a opção de reinício.

downloads-gui-loading-help = Lendo a fila e o histórico deste perfil.

downloads-gui-loading-title = Carregando downloads

downloads-gui-local-sha256 = Impressão digital SHA-256 local

downloads-gui-lookup-label = Consulta de registro

downloads-gui-lookup-pending = Lendo o UUID selecionado. Os detalhes anteriores serão mantidos até a chegada da resposta.

downloads-gui-mirrors-empty = Nenhuma alternativa configurada

downloads-gui-mirrors-label = Origens alternativas

downloads-gui-newer = Mais recentes

downloads-gui-older = Mais antigos

downloads-gui-operation-busy = Aguarde a confirmação da operação atual antes de enviar outra.

downloads-gui-options = Opções…

downloads-gui-origin = Origem

downloads-gui-overview = Visão geral

downloads-gui-overview-accessible = Resumo do download

downloads-gui-pausing = Pausando…

downloads-gui-payload-cap-label = Limite de velocidade dos dados do arquivo

downloads-gui-payload-unlimited = Sem limite por tarefa

downloads-gui-queue-options = Fila e prioridade…

downloads-gui-queue-priority-label = Fila / prioridade

downloads-gui-queue-unavailable = Fila indisponível

downloads-gui-received = Recebido

downloads-gui-recovery-cancelled = O download foi cancelado. Reiniciar do zero mantém o arquivo temporário anterior.

downloads-gui-recovery-held = Salvo na fila. O download só começará quando você escolher Iniciar. Você pode editar as opções ou cancelar.

downloads-gui-recovery-mismatch = A impressão digital não corresponde à referência. O arquivo temporário foi preservado e não foi publicado. Confira a referência antes de baixar novamente.

downloads-gui-recovery-pausing = Salvando gravações pendentes antes de pausar.

downloads-gui-recovery-resumable = Talvez seja possível reutilizar os dados salvos. Retomar verificará o arquivo e o servidor novamente antes de continuar.

downloads-gui-recovery-unavailable = Nenhum ponto válido de retomada disponível. Você pode reiniciar do zero e manter o arquivo temporário anterior.

downloads-gui-refresh = Atualizar

downloads-gui-refresh-first = Atualizar primeira página

downloads-gui-resources = Recursos

downloads-gui-resources-accessible = Limites do perfil e uso lógico do armazenamento

downloads-gui-restart = Reiniciar do zero…

downloads-gui-restart-confirm = Confirmar reinício

downloads-gui-restart-confirm-label = Confirmar reinício do zero

downloads-gui-retired-label = Registro removido

downloads-gui-retired-record = Registro removido

downloads-gui-retry-stale = A tarefa mudou ou foi desconectada. Confira o estado antes de reiniciar.

downloads-gui-search = Pesquisar

downloads-gui-search-accessible = Buscar downloads por nome ou UUID · Enter aplica

downloads-gui-sections = Seções

downloads-gui-settings-shortcut = Configurações, Ctrl+vírgula

downloads-gui-status = Status

downloads-gui-record-inspected = Registro examinado · Revisão { $revision }

downloads-gui-streams-label = Fluxos ativos / limite

downloads-gui-switch-language = Alterar idioma

downloads-gui-throughput-label = Velocidade útil

downloads-gui-transfer-mode = Modo de transferência

downloads-gui-unread-help = Verifique a conexão com o serviço local e atualize a lista.

downloads-gui-unread-title = Downloads indisponíveis

downloads-gui-verification-label = Comparação

downloads-gui-your-downloads = Seus downloads

downloads-gui-inspect-current = Examinar estado atual

downloads-gui-job-operation = Operação sobre a tarefa

downloads-gui-keyboard-help = Ctrl+N adicionar · Ctrl+F buscar · ↑↓ selecionar · Enter detalhes · Ctrl+PageUp/PageDown mais recentes/antigos · Ctrl+R primeira página · S iniciar · P pausar · R retomar. Fechar mantém os downloads em execução.

downloads-gui-pending-configuration = Aguardando confirmação das configurações. Os campos editados serão mantidos.

downloads-gui-pending-links = Aguardando confirmação do lote de Links. As entradas e este rascunho de download serão mantidos.

downloads-gui-pending-resources = Aguardando confirmação dos recursos. Os campos editados serão mantidos.

downloads-gui-reconnect = Reconectar

downloads-gui-reconnected-catalog = Conexão restabelecida. Atualize o catálogo. A página e a busca serão mantidas.

downloads-gui-reconnected-detail = Conexão restabelecida. Examine este UUID novamente. O último estado conhecido será mantido.

downloads-gui-actions-aria = Ações: { $name }

downloads-gui-cancel-description = Cancelar: { $name }. O download será interrompido. O arquivo parcial e os arquivos concluídos serão preservados.

downloads-gui-close = Fechar

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · Registro removido do histórico r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = Todos

downloads-gui-filter-state = Estado: { $state }

downloads-gui-inspection-error = { $detail } Atualize este registro para tentar novamente sem iniciar um download.

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = Lote { $id } r{ $revision }

downloads-gui-origin-custom = Personalizado

downloads-gui-origin-global = Padrão global herdado

downloads-gui-origin-global-revision = Global r{ $revision }

downloads-gui-origin-mixed = Origem de cada campo

downloads-gui-origin-profile = Perfil { $id } r{ $revision }

downloads-gui-origin-queue = Herdado da fila { $id } r{ $revision }

downloads-gui-payload-cap = { $rate } bytes/s

downloads-gui-policy-origins = Modo: { $mode } · Fluxos: { $streams } · Velocidade: { $rate }

downloads-gui-priority-high = Alta

downloads-gui-priority-low = Baixa

downloads-gui-priority-normal = Normal

downloads-gui-problem-technical = Trecho não traduzido do diagnóstico original: { $message } · Ação original: { $action }

downloads-gui-profile-summary = Perfil: { $profile } · Ativas: { $active }

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received } / desconhecido

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = Recuperando tarefas pendentes: { $pending }. Aguarde a recuperação antes de alterar um download.

downloads-gui-retired-detail = Registro removido do histórico · { $id } · r{ $previous } → r{ $revision } · comprovante { $sequence }. O comprovante será aberto na biblioteca quando a ação pendente terminar. Não há uma tarefa executável.

downloads-gui-retry-description = Reiniciar: { $name }. O download começará do zero. O arquivo temporário anterior será mantido separadamente. Recebidos: { $received } · Persistidos em disco: { $durable }.

downloads-gui-row-retired = Registro { $id } removido do histórico. Examine o comprovante ou atualize o catálogo.

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = Resultados: { $filter }

downloads-gui-scope-queue = Resultados: { $filter } · Fila { $queue }

downloads-gui-scope-queue-search = Resultados: { $filter } · Fila { $queue } · Busca: { $search }

downloads-gui-scope-search = Resultados: { $filter } · Busca: { $search }

downloads-gui-search-placeholder = Pesquisar por nome ou UUID

downloads-gui-shown = Exibidos: { $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }

downloads-units-size = { $amount } { $unit }

downloads-units-rate = { $amount } { $unit }/s

downloads-units-seconds = { $seconds } s

downloads-units-minutes = { $minutes } min { $seconds } s

downloads-units-hours = { $hours } h { $minutes } min { $seconds } s

downloads-gui-keyboard-settings = Tab percorre Transferência, Perfis, Recursos e Integração com o navegador · Ctrl+vírgula abre Configurações.

downloads-gui-keyboard-library = Ctrl+F busca · ↑↓ selecionam · Enter examina · Esc volta. Abrir e localizar são ações explícitas. Remover um registro mantém os arquivos.

downloads-gui-keyboard-schedule = Tab percorre dias, horários, fuso e ações · Ctrl+Enter salva sem ativar · Ctrl+Shift+P solicita a prévia · F5 atualiza o estado e a revisão mantendo os campos · Esc volta e mantém o rascunho. Desativar não retoma os downloads.

downloads-gui-keyboard-queues = Ctrl+Shift+Q Filas · Tab percorre os controles · Esc volta. A prioridade distribui admissões e não altera a largura de banda. Fechar mantém o daemon em execução.

downloads-gui-keyboard-links = Ctrl+Shift+N Links · Ctrl+O importar arquivos · Ctrl+Enter revisar · ↑↓ escolher linha · Espaço incluir · Enter editar · Esc voltar. Importar e colar não iniciam downloads.

downloads-gui-compact-exact = { $compact } ({ $exact })

downloads-cli-wait-detached = Cliente desconectado. O daemon mantém a tarefa.

downloads-cli-wait-timeout = Tempo de espera esgotado. O daemon mantém a tarefa.

completion-cli-about = Escrever um script de autocompletar na saída padrão. A geração não instala o script nem inicia o daemon.

completion-cli-shell = Shell que carregará o script.

completion-cli-script-only = Os scripts de autocompletar são scripts de shell. Omita --json para gerar um.

completion-cli-write-failed = Não foi possível escrever o script de autocompletar

completion-cli-no-directory-match = Nenhum diretório correspondente

downloads-help-root = Liquid — downloads gerenciados por um daemon local

downloads-help-exits = Sair da TUI ou interromper --wait desconecta o cliente e mantém a tarefa. Códigos de saída: 0 sucesso, 1 falha, 2 argumentos, 3 intervenção, 4 daemon/protocolo, 5 tempo esgotado.

downloads-help-url = URL de origem HTTP/HTTPS.

downloads-help-output = Caminho do arquivo de destino. Os arquivos existentes nunca são sobrescritos.

downloads-help-queue = UUID da fila. Os campos omitidos herdam seus valores.

downloads-help-queue-revision = Revisão da fila na primeira admissão. Se omitida, será lida para reconciliar novas tentativas.

downloads-help-filename = Nome do arquivo no diretório herdado. Não informe um caminho.

downloads-help-sha = SHA-256 de referência: 64 dígitos hexadecimais. A publicação exige uma correspondência.

downloads-help-hold = Salvar sem iniciar. Execute liquid start UUID para começar o download.

downloads-help-wait = Aguardar o resultado. Uma pausa encerra a espera com código 3. Ctrl+C apenas desconecta.

downloads-help-timeout = Segundos para --wait: de 1 a 31536000. O download continua após o tempo limite.

downloads-help-inherit-mode = Herdar o modo de transferência.

downloads-help-inherit-streams = Herdar o limite de fluxos.

downloads-help-inherit-rate = Herdar o limite de velocidade. --rate 0 remove o limite próprio da tarefa.

downloads-help-filter-scope = Filtra a lista sem alterar as tarefas.

downloads-help-filter-missing = Indisponível: { $id }

downloads-error-rate-scope-capacity = Os limites de taxa estão em uso ou o crédito disponível ainda está sendo reposto. Aguarde e verifique a tarefa antes de tentar novamente. Código: { $code }.

downloads-error-rate-scope-in-use = Outra transferência desta tarefa ainda usa o limite de taxa. Aguarde a conclusão e atualize o estado. Código: { $code }.

downloads-reason-queue-wait = Um fluxo está aguardando o limite de velocidade da fila.

downloads-reason-budget-wait = Um fluxo aguarda capacidade de transferência local.

downloads-cli-signal-unavailable = Não foi possível monitorar a interrupção. O daemon continua em execução.

downloads-selection-mark = Marcar

downloads-selection-marked-row = Marcado · { $row }

downloads-selection-unmark = Desmarcar

downloads-selection-review = Revisar seleção

downloads-selection-apply = Aplicar

downloads-selection-clear = Limpar seleção

downloads-selection-back = Voltar sem enviar

downloads-selection-close = Fechar

downloads-selection-notice = Somente as revisões listadas serão afetadas. Cada download tem seu próprio resultado. Uma pausa aceita ainda pode estar aguardando gravações em disco.

downloads-selection-waiting = Aguardando o comprovante do daemon.

downloads-selection-unconfirmed = Resultado não confirmado. Examine cada UUID marcado antes de decidir como prosseguir. Limpar esta tela não cancela nem repete o comando.

downloads-selection-result-title = Resultados da seleção

downloads-selection-operation = { $action } · Solicitação { $request }

downloads-selection-scope = { $count ->
    [one] { $count } download marcado
   *[other] { $count } downloads marcados
    }

downloads-selection-target = { $id } · revisão { $revision }

downloads-selection-accepted = { $target } · Aceito: { $state }, revisão { $revision }

downloads-selection-invalid = [{ $code }] Selecione de 1 a 32 UUIDs distintos, cada um com sua revisão positiva observada.

downloads-selection-full = [{ $code }] As 32 posições estão ocupadas. Desmarque um download antes de marcar outro.

downloads-selection-duplicate = [{ $code }] Um UUID aparece duas vezes. Inclua cada UUID uma única vez.

downloads-selection-uncertain-error = [{ $code }] Resultado não confirmado. Examine este UUID antes de decidir sobre outra ação.

downloads-selection-not-attempted = [{ $code }] Nenhuma ação foi executada neste download porque um resultado anterior não foi confirmado.

downloads-selection-tui-hint = Espaço Marcar   M Revisar

downloads-selection-tui-review-keys = Esquerda/Direita Ação   Cima/Baixo Rolar   Enter Revisar   X Limpar   Esc Voltar

downloads-selection-tui-confirm-keys = Y Aplicar   Esc Voltar

downloads-selection-tui-read-keys = Cima/Baixo Rolar   X Limpar   Esc Voltar

downloads-selection-tui-pending-keys = Cima/Baixo Rolar   Esc Voltar

downloads-selection-tui-offline = Atualize a conexão e aguarde a recuperação do perfil antes de enviar.

downloads-selection-tui-empty = Nenhum download marcado. Volte e pressione Espaço em cada linha que deseja marcar.

downloads-selection-cli-help = Revisar um comando de controle para revisões específicas de tarefas. Nada é enviado sem --apply.

downloads-selection-cli-targets = De 1 a 32 entradas UUID@REV distintas na ordem de processamento.

downloads-selection-cli-apply = Enviar apenas uma vez as revisões exatas que foram revisadas. Cada linha pode falhar separadamente.

downloads-selection-cli-preview = Revisão local. Para enviar, repita exatamente estes argumentos com --apply.

downloads-gui-start-title = Seu primeiro download

downloads-gui-start-caption = Arraste um link aqui ou cole uma URL para começar.

downloads-gui-paste = Colar link

downloads-gui-keys = Atalhos de teclado

downloads-gui-active = Ativas

downloads-gui-activity = Atividade

downloads-gui-files = Arquivos

downloads-gui-origins = Fontes

downloads-gui-job-options = Opções

downloads-gui-all-actions = Pesquisar ações

downloads-gui-clear-search = Limpar filtros

downloads-gui-global-speed = Velocidade total

downloads-gui-protocols = Outros protocolos

downloads-gui-close-notice = As transferências continuam após fechar esta janela.
