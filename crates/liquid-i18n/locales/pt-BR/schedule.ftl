## Schedule. Missing translations use the English catalog.

schedule-enabled = Ativado

schedule-disabled = Desativado

schedule-not-set = Não configurado

schedule-yes = Sim

schedule-no = Não

schedule-day-mon = Segunda-feira

schedule-day-tue = Terça-feira

schedule-day-wed = Quarta-feira

schedule-day-thu = Quinta-feira

schedule-day-fri = Sexta-feira

schedule-day-sat = Sábado

schedule-day-sun = Domingo

schedule-result-idle = Nenhuma ação pendente

schedule-result-saved = Salvo sem ativar

schedule-result-disabled = Desativado

schedule-result-removed = Removido

schedule-result-paused = Pausa automática concluída

schedule-result-continued = Continuação automática concluída

schedule-result-skipped-manual = Pausa manual preservada

schedule-result-waiting-barrier = Aguardando gravações pendentes

schedule-result-deferred-quota = Continuação aguardando cota

schedule-result-manual-override = Controle manual até a próxima transição

schedule-result-clock-behind = Relógio atrasado em relação à última transição confirmada

schedule-result-needs-review = Revisão necessária antes de admitir novos downloads

schedule-month-jan = janeiro

schedule-month-feb = fevereiro

schedule-month-mar = março

schedule-month-apr = abril

schedule-month-may = maio

schedule-month-jun = junho

schedule-month-jul = julho

schedule-month-aug = agosto

schedule-month-sep = setembro

schedule-month-oct = outubro

schedule-month-nov = novembro

schedule-month-dec = dezembro

schedule-date = { $day } de { $month } de { $year }, { $clock }

schedule-date-utc = { $date } UTC

schedule-date-transition = { $local } ({ $offset } · UTC { $utc })

schedule-date-unavailable = Data indisponível

schedule-problem-conflict = Outro cliente alterou o agendamento. Atualize o estado e adote explicitamente a revisão antes de enviar novamente. Código: { $code }.

schedule-problem-stale = Esta prévia está desatualizada. Atualize-a e confira os efeitos antes de ativar. Código: { $code }.

schedule-problem-indeterminate = Não foi possível confirmar o resultado. Mantenha o identificador da solicitação e consulte o estado antes de considerar repetir a operação. Código: { $code }.

schedule-problem-owner-limit = Esta pausa excede o número de tarefas que ela pode controlar. Reduza o número de tarefas ativas e revise novamente. Código: { $code }.

schedule-problem-not-configured = Nenhum agendamento salvo. Primeiro salve uma janela desativada e confira a prévia antes de ativá-la. Código: { $code }.

schedule-problem-quota = A cota de metadados não tem crédito suficiente para esta operação. Confira Recursos ou remova do histórico os registros de que não precisa e atualize o estado. Código: { $code }.

schedule-problem-origin = O identificador pertence ao controle automático. Use um novo identificador para uma nova ação manual. Código: { $code }.

schedule-problem-input = Os dados do agendamento são inválidos. Verifique os dias, os horários distintos e o fuso IANA. Mantenha o rascunho. Código: { $code }.

schedule-problem-calendar = Não foi possível calcular uma janela dentro do calendário compatível. Confira a data e o fuso e solicite outra prévia. Código: { $code }.

schedule-problem-invalid-view = O estado recebido é inválido. A última visualização válida foi mantida. Atualize-a antes de agir. Código: { $code }.

schedule-problem-zone = O fuso IANA não consta nos dados de fuso da versão do daemon. Confira o nome exato e solicite outra prévia. Código: { $code }.

schedule-problem-technical = Erro técnico sem tradução específica ({ $code }). Confira o diagnóstico da operação e atualize o estado antes de repeti-la.

schedule-gui-activation-requirements = Primeiro salve esta configuração desativada. Para ativar, são necessárias a mesma configuração, uma prévia atual e as revisões observadas do agendamento e do perfil.

schedule-gui-back = Voltar ao agendamento

schedule-gui-disable = Desativar agendamento

schedule-gui-disabled-description = Agendamento salvo e desativado.

schedule-gui-discard-tracking = Descartar acompanhamento local

schedule-gui-draft-only = Nenhum agendamento salvo. Estes campos são um rascunho local.

schedule-gui-edge-close = Fechar janela

schedule-gui-edge-open = Abrir janela

schedule-gui-editor-policy = Uma janela semanal por perfil. Se um horário não existir, a janela inteira será ignorada. Se o horário se repetir, será usada a primeira ocorrência. Após a suspensão, apenas a transição mais recente será reconciliada.

schedule-gui-enable = Ativar agendamento

schedule-gui-enabled-description = Agendamento ativado no daemon.

schedule-gui-end-label = Fim · HH:MM

schedule-gui-field-days-error = Selecione pelo menos um dia de início.

schedule-gui-field-end-error = Fim: use HH:MM diferente do início. Um horário anterior encerra a janela no dia seguinte.

schedule-gui-field-start-error = Início: use HH:MM entre 00:00 e 23:59.

schedule-gui-field-zone-error = Fuso: digite um nome IANA em ASCII de até 64 bytes, como America/Mexico_City.

schedule-gui-last-known = Último estado conhecido. Atualize os dados do daemon antes de agir.

schedule-gui-notice-confirmed = Comprovante da operação confirmado. Confira o resultado do agendamento. A pausa ainda pode estar aguardando gravações.

schedule-gui-notice-discarded = Acompanhamento local descartado. A operação do daemon não foi cancelada nem repetida.

schedule-gui-notice-refreshed = Estado e revisão atualizados. O rascunho foi mantido.

schedule-gui-operation-scope = Salvar desativa o agendamento. Desativar ou remover não retoma o perfil. As tarefas retidas na fila e as pausas individuais são preservadas. O daemon continua após fechar o cliente. Ele não desperta o computador nem executa enquanto estiver parado.

schedule-gui-overnight = Termina no dia seguinte ao dia de início selecionado.

schedule-gui-owns-pause = Este agendamento é responsável pela pausa. Ele pode retomar apenas as tarefas que pausou e que permitem retomada.

schedule-gui-preview-action = Prévia · sem efeitos

schedule-gui-preview-closed-effect = Se ativado agora, bloqueia novos inícios e solicita a pausa das transferências caso o perfil estivesse aberto. As pausas manuais são mantidas e as gravações e publicações precisam terminar.

schedule-gui-preview-expired = A prévia expirou ou o estado mudou. Atualize a prévia antes de ativar.

schedule-gui-preview-open-effect = Se ativado agora, só pode retomar uma pausa iniciada por este agendamento. Uma pausa manual não será retomada.

schedule-gui-preview-pending = A prévia aparece quando o daemon retorna o calendário. Consultá-la não ativa o agendamento.

schedule-gui-preview-title = Prévia do agendamento

schedule-gui-refresh-preview = Atualizar prévia

schedule-gui-refresh-state = Atualizar estado e revisão · F5

schedule-gui-remove = Remover agendamento

schedule-gui-save = Salvar desativado

schedule-gui-stale-revision = Outro cliente alterou o agendamento. Atualize a revisão. Os campos editados serão mantidos.

schedule-gui-start-days = Dias de início

schedule-gui-start-label = Início · HH:MM

schedule-gui-title = Agendamento semanal do perfil

schedule-gui-unknown-help = Consulte o comprovante da mesma solicitação. Descartar o acompanhamento não cancela nem repete os efeitos no daemon.

schedule-gui-unobserved = Agendamento ainda não consultado.

schedule-gui-waiting-response = Aguardando resposta. O rascunho será mantido.

schedule-gui-zone-label = Fuso IANA · explícito

schedule-gui-field-aria = { $label } · Exemplo: { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = Detalhe técnico, possivelmente abreviado: { $details }

schedule-gui-manual-until = Controle manual até { $until }

schedule-gui-last-transition = Última transição registrada: { $time }

schedule-gui-preview-meta = IANA { $version } · UTC e deslocamento explícitos · Calculado em { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day }: selecionado

schedule-gui-day-unselected = { $day }: não selecionado

schedule-gui-omitted = { $count ->
        [0] Nenhuma janela omitida por horário local inexistente no período.
        [one] Uma janela omitida por horário local inexistente no período.
       *[other] { $count } janelas omitidas por horário local inexistente no período.
    }

schedule-gui-phase-awaiting-ack = Aguardando confirmação de recebimento

schedule-gui-phase-awaiting-barrier = Aguardando a persistência das gravações

schedule-gui-phase-settled = Estado confirmado

schedule-gui-phase-rejected = Solicitação rejeitada

schedule-gui-phase-indeterminate = Resultado não confirmado. Examine o estado atual.

schedule-gui-phase-reconciled = Estado consultado. Isso não comprova a admissão original.

schedule-gui-error-preview-changed = O agendamento ou o perfil mudou. Atualize o estado e a prévia. O rascunho será mantido.

schedule-gui-error-read-timed-out = O prazo para leitura terminou. Atualize explicitamente. O rascunho será mantido.

schedule-tui-refreshed-conflict = Edição mantida. Compare as revisões e escolha Usar revisão atual antes de uma nova intenção. Solicite outra prévia.

schedule-tui-refreshed = Estado atualizado. Edição local mantida.

schedule-tui-read-expired = O prazo de leitura terminou. F5 consulta novamente. O rascunho e a intenção pendente serão mantidos.

schedule-tui-preview-unconfirmed = Prévia não confirmada. Mantenha a edição e solicite a prévia novamente.

schedule-tui-preview-mismatch = A edição mudou ou a resposta não corresponde à solicitação. Solicite outra prévia.

schedule-tui-conflict-guidance = F5 mantém a edição. Compare e escolha Usar revisão atual antes de salvar novamente.

schedule-tui-receipt-confirmed = Comprovante confirmado. Salvar, desativar e remover nunca retomam o perfil.

schedule-tui-preview-blocked = Atualize e reconcilie a operação pendente antes de solicitar outra prévia.

schedule-tui-complete-editor = Salve uma janela desativada ou termine primeiro de preencher o editor.

schedule-tui-profile-observation-required = É necessária uma observação válida do controle do perfil.

schedule-tui-requesting-preview = Solicitando prévia ao daemon. Nada será salvo ou ativado.

schedule-tui-mutation-blocked = Atualize ou examine o comprovante pendente. A intenção não será repetida.

schedule-tui-enable-stale = Só é possível ativar a janela salva com uma prévia atual e a mesma revisão do perfil. Solicite outra prévia.

schedule-tui-paste-invalid = Cole uma única linha dentro do limite deste campo.

schedule-tui-discard-prefix = Intenção local descartada:

schedule-tui-discard-effect = O efeito no daemon não foi repetido nem cancelado.

schedule-tui-rebased = Base atualizada. Campos mantidos. Confira antes de salvar.

schedule-tui-field-limit = Limite do campo atingido. Nenhuma entrada foi truncada.

schedule-tui-action-edit = Editar janela semanal

schedule-tui-action-preview-saved = Visualizar janela salva

schedule-tui-action-disable = Desativar sem retomar

schedule-tui-action-review-enable = Revisar ativação

schedule-tui-action-remove = Remover configuração

schedule-tui-action-refresh = Atualizar estado/comprovante

schedule-tui-action-back = Voltar

schedule-tui-action-create = Criar ou retomar rascunho local

schedule-tui-action-enable = Ativar janela atual

schedule-tui-action-preview-back = Voltar e manter as alterações

schedule-tui-action-preview-refresh = Atualizar prévia

schedule-tui-action-remove-confirm = Remover e manter o estado do perfil

schedule-tui-action-remove-keep = Manter configuração

schedule-tui-action-discard-tracking = Descartar intenção local

schedule-tui-request-preview = Solicite uma prévia.

schedule-tui-remove-explanation = Remover este agendamento não abre a admissão nem altera tarefas ou arquivos.

schedule-tui-unavailable = Agendamento indisponível. F5 consulta o estado.

schedule-tui-stale = Última observação. Atualize antes de fazer alterações.

schedule-tui-reading = Lendo estado/comprovante…

schedule-tui-preview-computing = O daemon está calculando a prévia…

schedule-tui-cannot-enable = Não é possível ativar. Salve a janela ou atualize a prévia e a revisão para CAS.

schedule-tui-help-days = Esquerda/Direita Dia Espaço Alternar Tab Campo
    Esc Manter F5 Estado

schedule-tui-help-edit = Tab Campo/Ação Enter Escolher
    Esc Manter F5 Estado Ctrl+U Limpar

schedule-tui-help-actions = Tab Ação Enter Escolher Esc Voltar
    F5 Estado PageUp/PageDown Informações

schedule-tui-editing = Em edição

schedule-tui-current = atual

schedule-tui-policies = Salvar desativa sem retomar. Horário inexistente: ignorar janela. Repetido: usar a primeira ocorrência. Após suspensão: reconciliar a última transição.

schedule-cli-overnight = Termina no dia seguinte

schedule-cli-empty = Crie uma janela semanal para este perfil.

schedule-cli-admission-blocked = Admissão bloqueada pelo agendamento. Revise-o ou desative-o. O controle manual do perfil pode continuar disponível.

schedule-cli-preview-readonly = Prévia. Não ativa nem salva.

schedule-cli-preview-current-open = Agora: só poderia retomar uma pausa iniciada por este agendamento.

schedule-cli-preview-current-close = Agora: solicitaria uma pausa do perfil e aguardaria as gravações.

schedule-cli-preview-policies = Horário inexistente: ignorar janela | Repetido: primeira ocorrência | Após suspensão: reconciliar a última transição

schedule-cli-unknown-guidance = Consulte schedule get antes de repetir. Mantenha exatamente o mesmo nonce, a revisão e os parâmetros.

schedule-tui-day-mon = Seg

schedule-tui-day-tue = Ter

schedule-tui-day-wed = Qua

schedule-tui-day-thu = Qui

schedule-tui-day-fri = Sex

schedule-tui-day-sat = Sáb

schedule-tui-day-sun = Dom

schedule-tui-days-required = Selecione pelo menos um dia

schedule-tui-distinct-times = Início e fim devem ser diferentes

schedule-tui-read-first = Consulte o agendamento com F5

schedule-tui-technical-error = Detalhe técnico, possivelmente abreviado: { $detail }

schedule-tui-discarded = Intenção local descartada: { $request }. O efeito no daemon não foi repetido nem cancelado.

schedule-tui-edit-revisions = Editando r{ $revision } | Atual r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = Dias

schedule-tui-field-start = Iniciar

schedule-tui-field-end = Fim

schedule-tui-field-zone = Fuso IANA

schedule-tui-field-preview = Prévia

schedule-tui-field-save = Salvar desativado

schedule-tui-field-use-revision = Usar revisão atual

schedule-tui-field-discard-edit = Descartar edição e carregar os valores salvos

schedule-tui-field-back = Voltar e manter as alterações

schedule-tui-phase-awaiting-ack = Aguardando comprovante

schedule-tui-phase-awaiting-barrier = Aguardando a persistência das gravações

schedule-tui-phase-indeterminate = Resultado não confirmado

schedule-tui-phase-settled = Confirmado

schedule-tui-phase-rejected = Rejeitado

schedule-tui-phase-reconciled = Estado examinado

schedule-cli-state-header = Agendamento r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = Último resultado: { $result }

schedule-cli-state-override = Controle manual até: { $time }

schedule-cli-state-transition = Última transição: { $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = Comprovante: { $request } / { $digest }

schedule-cli-preview-computed = Calculado em: { $time } | tzdb { $version }

schedule-cli-preview-open = Permitir | { $time }

schedule-cli-preview-close = Pausar | { $time }

schedule-cli-preview-omitted = Janelas omitidas: { $count }

schedule-cli-preview-stamp = Identificador da prévia: { $stamp }

schedule-cli-error-days = Use os nomes ISO dos dias da semana separados por vírgulas: mon,tue,wed,thu,fri,sat,sun

schedule-cli-error-repeat-day = Dia da semana repetido

schedule-cli-error-empty-days = Selecione pelo menos um dia

schedule-cli-error-stamp = O identificador da prévia deve ter 64 dígitos hexadecimais em minúsculas

schedule-cli-transport-error = O daemon de agendamento não foi confirmado. Detalhe técnico: { $detail }

schedule-cli-unknown-detail = Resultado não confirmado: { $detail }

schedule-cli-unknown-intent = Preserve esta intenção: { $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = Agendamento semanal do perfil, com prévia e ativação explícitas.

schedule-cli-help-policies = Salvar desativa. Desativar ou remover não retoma o perfil. Gap=SkipWindow (horário inexistente: ignorar janela) · Fold=Earlier (repetido: primeira ocorrência) · Misfire=ReconcileLatest (transição perdida: reconciliar a mais recente).

schedule-cli-help-get = Consultar a configuração, o controle manual e o último resultado sem executar ações.

schedule-cli-help-preview = Visualizar até quatro transições sem salvar nem ativar.

schedule-cli-help-save = Salvar sempre desativado e manter a pausa do perfil.

schedule-cli-help-enable = Ativar com a prévia do daemon e verificação CAS do perfil. Não inicia tarefas retidas na fila nem repete tarefas com falha.

schedule-cli-help-disable = Desativar efeitos futuros sem jamais retomar uma pausa do perfil.

schedule-cli-help-remove = Remover a configuração e manter tarefas, arquivos e a pausa atual.

schedule-cli-help-days = Dias de início: mon,tue,wed,thu,fri,sat,sun. Segunda-feira é o bit 0.

schedule-cli-help-start = Horário civil de início em HH:MM no formato de 24 horas.

schedule-cli-help-end = Horário de fim distinto em HH:MM. Um horário anterior ao início indica o dia seguinte.

schedule-cli-help-zone = Fuso IANA exato, como America/Mexico_City. O daemon valida suas regras.

schedule-cli-help-request = UUID da intenção. Ao reconciliar, mantenha a revisão e os parâmetros originais.

schedule-cli-help-revision = Revisão observada do agendamento. Se omitida, será lida uma vez.

schedule-cli-help-profile-revision = Revisão do controle do perfil vinculada ao identificador da prévia original.

schedule-cli-help-preview-stamp = Identificador exato da prévia. Sem estas opções, o estado será lido e uma nova prévia será solicitada.

schedule-cli-help-limit = Número de transições de 1 a 4.

schedule-cli-help-json = Saída JSON versionada, sem informações de progresso na saída padrão.

schedule-cli-help-no-color = Desativar cores. Também respeita NO_COLOR.

schedule-cli-help-lang = Idioma da saída legível.

schedule-cli-help-profile = Perfil local compartilhado do daemon.

pc-phase-running = Admissão aberta

pc-phase-pausing = Pausando: aguardando gravações

pc-phase-paused = Perfil pausado

pc-action-pause = Pausar perfil

pc-action-continue = Continuar perfil

pc-conflict = O perfil mudou. Atualize o estado antes de enviar outra solicitação. Código: { $code }.

pc-barriers = Aguarde o término das gravações pendentes e atualize o perfil. Código: { $code }.

pc-indeterminate = Consulte o comprovante da mesma solicitação antes de agir novamente. Código: { $code }.

pc-invalid = O estado do perfil é inválido. Atualize a última observação. Código: { $code }.
