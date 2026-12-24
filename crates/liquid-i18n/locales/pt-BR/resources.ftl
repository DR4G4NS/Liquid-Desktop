## Resources. Missing translations use the English catalog.

resources-common-conflict = Outro cliente alterou os recursos. Compare os valores atuais e atualize a revisão antes de salvar. Seu rascunho será mantido. Código: { $code }

resources-common-invalid-limits = Use de 1 a 64 tarefas, fluxos ou gravadores por volume e uma taxa de até 1 TiB/s ou sem limite próprio. Corrija os campos antes de salvar. Código: { $code }

resources-common-invalid-quotas = Cada cota lógica deve ficar entre 65536 bytes e 1 TiB. Reduzi-la preserva as reservas e os arquivos existentes. Código: { $code }

resources-common-quota-exceeded = Uma cota lógica impede esta operação. Confira o uso e as reservas. Aumente a cota ou remova explicitamente registros, preservando os arquivos. Código: { $code }

resources-common-revision = Revisão: { $value }

resources-common-active = Tarefas ativas: { $value }

resources-common-global-streams = Fluxos globais: { $value }

resources-common-host-streams = Fluxos por host: { $value }

resources-common-writers = Gravadores por volume: { $value }

resources-common-global-rate = Taxa global: { $value }

resources-common-host-rate = Taxa por host: { $value }

resources-common-quota-revision = Revisão das cotas: { $value }

resources-common-job-json = JSON das tarefas: { $value } B

resources-common-metadata = Metadados: { $value } B

resources-common-ledger = Registro de retomada: { $value } B

resources-common-events = Eventos: { $value } B

resources-home-title = Configurações do perfil

resources-home-scope = Configurações compartilhadas entre desktop e terminal. Os rascunhos são mantidos durante a navegação. As alterações entram em vigor ao salvar.

resources-home-draft = Rascunho salvo: { $name }

resources-home-resume = Retomar edição

resources-home-discard = Descartar esta edição local

resources-home-transfer = Transferência

resources-home-defaults = Padrões globais r{ $revision } · { $mode } · limite de { $streams } fluxos

resources-home-transfer-scope = Política e diretório para novos downloads. Downloads e lotes já aceitos mantêm suas opções.

resources-home-edit-defaults = Editar padrões globais

resources-home-profiles = Perfis de transferência

resources-home-profiles-summary = Perfis salvos: { $count }. Configurações reutilizáveis que as filas podem herdar campo a campo.

resources-home-manage-profiles = Gerenciar perfis

resources-home-resources = Recursos

resources-home-limits = Limites r{ $revision } · { $jobs } tarefas ativas · { $streams } fluxos globais · { $writers } gravadores por volume

resources-home-resources-scope = Limites de tarefas, fluxos, gravadores e velocidade, além do uso lógico do armazenamento. Ao reduzir o número de tarefas ativas, os downloads em execução continuam e os próximos aguardam.

resources-home-open-resources = Ver recursos compartilhados

resources-tui-options-per-field = Opções por campo

resources-tui-profile-limits = Limites do perfil

resources-tui-mirrors = Espelhos

resources-tui-transfer-policy = Política de transferência

resources-tui-mode-keep-inherit-value = Modo: keep/inherit/valor

resources-tui-streams-keep-inherit-1-64 = Fluxos: keep/inherit/1..64

resources-tui-rate-keep-inherit-0 = Velocidade: keep/inherit/0..

resources-tui-mode-inherit-value = Modo: herdar/definir valor

resources-tui-streams-inherit-1-64 = Fluxos: inherit/1..64

resources-tui-rate-inherit-0 = Velocidade: inherit/0..

resources-tui-empty = vazio

resources-tui-supplied = informado

resources-tui-waiting-for-confirmation = Aguardando confirmação...

resources-tui-prepare-ctrl-g-previews = [ Preparar · Ctrl+G para visualizar ]

resources-tui-apply-list-empty-clears = [ Aplicar lista · Deixe vazia para limpar ]

resources-tui-apply = [ Aplicar ]

resources-tui-refresh-revision-keep-fields = [ Atualizar revisão e manter os campos ]

resources-tui-discard-edits-reload-observed = [ Descartar alterações e recarregar valores consultados ]

resources-tui-up-down-tab-choose-enter-open = Cima/Baixo/Tab Escolher Enter Abrir

resources-tui-transfer-defaults = Padrões de transferência

resources-tui-new-downloads-accepted-jobs-keep-their-options = Novos downloads. As tarefas já aceitas mantêm suas opções.

resources-tui-transfer-profiles = Perfis de transferência

resources-tui-reusable-recipes-selected-by-queues = Configurações reutilizáveis selecionadas pelas filas.

resources-tui-resources = Recursos

resources-tui-shared-limits-and-observed-logical-usage = Limites compartilhados e uso lógico observado.

resources-tui-shared-daemon-settings = Configurações compartilhadas do daemon

resources-tui-individual-metadata-limits = Limites individuais de metadados

resources-tui-incompatible-limits-use-the-same-version = Limites incompatíveis. Use a mesma versão.

resources-tui-per-item-technical-limits-read-only-here = Limites técnicos por item, somente para leitura nesta tela.

resources-tui-global-byte-quotas-and-reservations-apply-per = Cotas globais em bytes e reservas se aplicam a cada grupo de armazenamento, separadamente destes limites.

resources-tui-storage-quotas = Cotas de armazenamento

resources-tui-quota-revision = Revisão das cotas

resources-tui-over-quota = | COTA EXCEDIDA

resources-tui-used-reserved-committed-quota-in-logical-bytes = Usado + reservado = comprometido / cota, em bytes lógicos.

resources-tui-lowering-quotas-preserves-reservations-and-active-downloads = Reduzir as cotas preserva as reservas e os downloads ativos. Novas admissões e aumentos de uso podem ter que aguardar ou ser recusados.

resources-tui-new-acceptance-pre-reserves-up-to-540672 = Cada nova admissão reserva antecipadamente até 540672 B de JSON e 65536 B de metadados. Uma cota pequena pode impedi-la.

resources-tui-events-are-pruned-by-bytes-and-a = A retenção de eventos é limitada por bytes e por uma janela de 1024 eventos, sem reserva persistente.

resources-tui-retire-records-to-free-metadata-or-raise = Remova registros para liberar metadados ou aumente a cota. O Liquid não exclui arquivos automaticamente.

resources-tui-observed-logical-use = Uso lógico observado

resources-tui-current-observation = Medição atual

resources-tui-last-observation-refresh = Última medição · Atualize

resources-tui-no-observation-connect-to-the-daemon = Nenhuma medição · Conecte-se ao daemon

resources-tui-invalid-counters-refresh-the-connection = Contadores inválidos · Atualize a conexão

resources-tui-accounting-revision = Revisão da contabilização

resources-tui-other-metadata = Outros metadados

resources-tui-retained-jobs = Tarefas mantidas

resources-tui-anchors = Âncoras

resources-tui-accepted-requests = Solicitações aceitas

resources-tui-retired-jobs = Tarefas removidas do histórico

resources-tui-ledger-blocks = Blocos do registro de retomada

resources-tui-ledger-generations = Gerações do registro de retomada

resources-tui-event-count = Número de eventos

resources-tui-text-utf-8-integer-8-logical-b = TEXT: UTF-8 · INTEGER: 8 B lógicos.

resources-tui-observed-logical-counts-quotas-and-reservations-are = Contagens lógicas observadas. Cotas e reservas são aplicadas por grupo de armazenamento.

resources-tui-not-disk-size-db-wal-indexes-backups = A contagem exclui o tamanho em disco, banco de dados/WAL, índices, backups e RSS.

resources-tui-downloaded-file-payload-bytes-are-outside-these = Os bytes de conteúdo dos arquivos baixados ficam fora dessas contagens.

resources-tui-revision-refreshed-four-fields-kept = Revisão atualizada. Os quatro campos foram mantidos.

resources-tui-wait-for-resource-confirmation-fields-are-kept = Aguarde a confirmação dos recursos. Os campos são mantidos.

resources-tui-refresh-the-daemon-observation-before-applying = Atualize a medição do daemon antes de aplicar.

resources-tui-quotas-changed-compare-and-refresh-the-revision = As cotas mudaram. Compare os valores e atualize a revisão. O rascunho será mantido.

resources-tui-use-whole-bytes-from-65536-to-1099511627776 = Use bytes inteiros de 65536 a 1099511627776 por grupo de armazenamento.

resources-tui-refresh-revision = [ Atualizar revisão ]

resources-tui-discard-edit = [ Descartar edição ]

resources-tui-compare-baseline-current-edited = [ Comparar valores iniciais/atuais/editados ]

resources-tui-lowering-preserves-credit-no-file-deletion = A redução preserva o crédito reservado e não exclui arquivos.

resources-tui-events-b = Eventos (B)

resources-tui-field-mode = Modo

resources-tui-field-stream-ceiling = Limite de fluxos

resources-tui-field-bytes-per-second = Bytes/s (0: sem limite)

resources-tui-field-link-1 = Link 1

resources-tui-field-link-2 = Link 2

resources-tui-field-link-3 = Link 3

resources-tui-field-link-4 = Link 4

resources-tui-field-active-jobs = Tarefas ativas

resources-tui-field-global-streams = Fluxos globais

resources-tui-field-host-streams = Fluxos por host

resources-tui-field-volume-writers = Gravadores por volume

resources-tui-field-global-rate = Bytes/s globais (0: sem limite)

resources-tui-field-host-rate = Bytes/s por host (0: sem limite)

resources-tui-field-value = { $label }: { $value }

resources-tui-current-value = Atual: { $value }

resources-tui-edited-value = Editado: { $value }

resources-tui-labelled-value = { $label }: { $value }

resources-tui-na = N/D

resources-tui-bytes = { $value } B

resources-tui-count-limit = { $label }: { $count } / { $limit }

resources-tui-metadata-http-url = URL HTTP

resources-tui-metadata-strong-etag = ETag forte

resources-tui-metadata-execution-base = JSON base de execução

resources-tui-metadata-legacy-record = Registro privado legado

resources-tui-metadata-transition-growth = Crescimento durante a transição

resources-tui-metadata-private-page = Página privada

resources-tui-metadata-public-job = DTO público da tarefa

resources-tui-metadata-diagnostic-text = Texto de diagnóstico

resources-tui-metadata-diagnostic-code = Código de diagnóstico

resources-tui-metadata-metric-reason = Motivo da métrica

resources-tui-pool-job-json = JSON das tarefas

resources-tui-pool-metadata = Metadados

resources-tui-pool-ledger = Registro de retomada

resources-tui-pool-events = Eventos

resources-tui-pool-commitment = { $label }: { $used } + { $reserved } = { $committed } / { $quota } B { $over }

resources-tui-active-reservations-count = Reservas ativas: { $active } · Admissões pendentes: { $pending }

resources-tui-legacy-reservations-count = Transições legadas: { $transitions } · Reservas de intenção legadas: { $intents }

resources-tui-quota-caption = Cotas · Rascunho r{ $revision } / { $observed }
    F2 Uso | F3 Limites

resources-tui-quota-baseline-current = Inicial: { $base } | Atual: { $current }

resources-tui-quota-job-json = JSON das tarefas (B)

resources-tui-quota-metadata = Metadados (B)

resources-tui-quota-ledger = Registro de retomada (B)

resources-tui-quotas-saved = Cotas de armazenamento salvas.

resources-tui-unexpected-quota-ack = Confirmação inesperada das cotas de armazenamento. Atualize a revisão e confira os valores antes de aplicar novamente. O rascunho foi mantido.

resources-gui-accepted-requests-2 = Solicitações aceitas

resources-gui-active-jobs-1-64 = Tarefas ativas (1–64)

resources-gui-apply-quotas = Aplicar cotas

resources-gui-back-keep-draft = Voltar e manter rascunho

resources-gui-back-keep-drafts = Voltar e manter rascunhos

resources-gui-ctrl-enter-applies-quotas-tab-moves-through-four-fields = Ctrl+Enter aplica as cotas. Use Tab para percorrer os quatro campos, a comparação e as ações. Esc mantém os dois rascunhos.

resources-gui-ctrl-enter-saves-resources-tab-moves-through-the-six = Ctrl+Enter salva os recursos. Use Tab para percorrer os seis campos e as ações. Esc mantém o rascunho.

resources-gui-diagnostic-code = Código de diagnóstico

resources-gui-diagnostic-text = Texto de diagnóstico

resources-gui-discard-edit = Descartar edição

resources-gui-discard-edit-load-current-values = Descartar edição e carregar os valores atuais

resources-gui-download-limits = Limites de download

resources-gui-edit-discarded-all-six-fields-now-show-the-current = Edição descartada. Os seis campos agora mostram os limites atuais. Nenhuma alteração foi aplicada.

resources-gui-events-b = Eventos (B)

resources-gui-execution-base-json = JSON base de execução

resources-gui-four-logical-byte-quotas-from-65536-b-to-1 = Quatro cotas em bytes lógicos, de 65536 B a 1 TiB. Reduzir uma cota preserva o crédito reservado e os downloads ativos. Novas admissões ou aumentos de uso podem ter que aguardar ou ser recusados. Remover registros libera espaço para metadados e preserva os arquivos. Uma nova admissão reserva antecipadamente até 540672 B de JSON e 65536 B de metadados. Uma cota pequena pode impedi-la. A retenção de eventos é limitada por bytes e por uma janela de 1024 eventos, sem reserva persistente. Estas cotas não medem o espaço físico livre nem a RSS.

resources-gui-global-speed-bytes-s-empty-or-0-for-no = Velocidade global (bytes/s · vazio ou 0 para remover o limite)

resources-gui-global-streams-1-64 = Fluxos globais (1–64)

resources-gui-http-url = URL HTTP

resources-gui-individual-metadata-limits = Limites individuais de metadados

resources-gui-job-anchors-2 = Âncoras de tarefas

resources-gui-job-and-anchor-json = JSON de tarefas e âncoras

resources-gui-ledger-blocks = Blocos do registro de retomada

resources-gui-ledger-generations = Gerações do registro de retomada

resources-gui-legacy-private-record = Registro privado legado

resources-gui-limits-changed-in-another-client-compare-current-values-and = Outro cliente alterou os limites. Compare os valores atuais e atualize a revisão. Seu rascunho será mantido.

resources-gui-limits-saved-for-all-downloads-in-this-profile = Limites salvos para todos os downloads deste perfil.

resources-gui-live-limits-for-all-downloads-in-this-profile-when = Limites em vigor para todos os downloads deste perfil. Ao reduzir o número de tarefas ativas, os downloads em execução continuam e os próximos aguardam. As velocidades contam os bytes dos arquivos e excluem TLS/TCP.

resources-gui-logical-profile-bytes-text-counts-its-original-utf-8 = Bytes lógicos do perfil: TEXT conta os bytes UTF-8 originais e cada INTEGER não nulo conta 8 bytes. O JSON inclui as âncoras de registros removidos. O registro de retomada inclui gerações anteriores mantidas. O total exclui o espaço físico do SQLite, índices, WAL, backups, arquivos baixados e memória/RSS. Cotas lógicas e reservas são aplicadas por grupo de armazenamento. Consulte Cotas de armazenamento.

resources-gui-logical-profile-storage-usage = Uso lógico do armazenamento do perfil

resources-gui-logical-total = Total lógico

resources-gui-metric-reason = Motivo da métrica

resources-gui-n-a = N/D

resources-gui-no-daemon-observation-yet-connect-the-profile-to-read = Ainda não há medições do daemon. Conecte o perfil para consultar o uso do armazenamento.

resources-gui-no-own-cap = sem limite próprio

resources-gui-no-valid-storage-observation-yet-the-daemon-will-be = Ainda não há medições válidas do armazenamento. O daemon será consultado novamente.

resources-gui-other-metadata = Outros metadados

resources-gui-private-page = Página privada

resources-gui-public-job-dto = DTO público da tarefa

resources-gui-quotas-changed-in-another-client-compare-current-values-and = Outro cliente alterou as cotas. Compare os valores atuais e atualize a revisão. Os campos serão mantidos.

resources-gui-read-only-individual-technical-limits-for-this-version-these = Limites técnicos individuais desta versão, somente para leitura. Os quatro grupos de armazenamento têm cotas globais próprias. Consulte ou edite as cotas globais e as reservas em Cotas de armazenamento.

resources-gui-reconnected-inspect-current-quotas-and-refresh-revision-before-retrying = Conexão restabelecida. Confira as cotas atuais e atualize a revisão antes de tentar novamente. Os campos serão mantidos.

resources-gui-reconnected-review-current-values-and-refresh-the-revision-before = Conexão restabelecida. Confira os valores atuais e atualize a revisão antes de salvar novamente. Os campos serão mantidos.

resources-gui-refresh-revision-keep-fields = Atualizar revisão e manter campos

resources-gui-resources = Recursos

resources-gui-resume-ledger = Registro de retomada

resources-gui-retained-events = Eventos mantidos

resources-gui-retained-records-2 = Registros mantidos

resources-gui-retired-records = Registros removidos do histórico

resources-gui-revision-refreshed-edited-fields-are-kept-no-changes-were = Revisão atualizada. Os campos editados foram mantidos e nenhuma alteração foi aplicada. Confira os valores e salve quando estiver pronto.

resources-gui-revision-refreshed-four-fields-are-kept = Revisão atualizada. Os quatro campos foram mantidos.

resources-gui-shared-resources = Recursos compartilhados

resources-gui-speed-per-host-bytes-s-empty-or-0-for = Velocidade por host (bytes/s · vazio ou 0 para remover o limite)

resources-gui-storage-observation-is-inconsistent-values-are-unavailable-reconnect-the = A medição do armazenamento é inconsistente e os valores estão indisponíveis. Reconecte o perfil para consultá-la novamente.

resources-gui-storage-quotas = Cotas de armazenamento

resources-gui-storage-quotas-saved-for-this-profile = Cotas de armazenamento salvas para este perfil.

resources-gui-storage-usage = Uso do armazenamento

resources-gui-storage-usage-is-read-only-tab-moves-through-panes = O uso do armazenamento é somente para leitura. Use Tab para percorrer os painéis e a opção Voltar. Esc mantém o rascunho dos limites.

resources-gui-streams-per-host-1-64 = Fluxos por host (1–64)

resources-gui-the-revision-changed-fields-are-kept-refreshing-the-revision = A revisão mudou. Os campos são mantidos. Atualizar a revisão não aplica o rascunho.

resources-gui-transition-growth = Crescimento durante a transição

resources-gui-use-whole-bytes-from-65536-to-1099511627776-per-pool = Use bytes inteiros de 65536 a 1099511627776 por grupo de armazenamento.

resources-gui-used-reserved-committed-quota-logical-bytes = Usado + reservado = comprometido / cota (bytes lógicos)

resources-gui-view-download-limits-keep-fields = Ver limites de download e manter campos

resources-gui-view-logical-storage-usage-keep-fields = Ver uso lógico do armazenamento e manter campos

resources-gui-view-storage-quotas-keep-both-drafts = Ver cotas de armazenamento e manter os dois rascunhos

resources-gui-waiting-for-resource-confirmation-you-can-view-the-panes = Aguardando a confirmação dos recursos. Você pode consultar os painéis. Os dois rascunhos serão mantidos.

resources-gui-writers-per-volume-1-64 = Gravadores por volume (1–64)

resources-gui-byte-value = { $value } B

resources-gui-commitment = { $used } + { $reserved } = { $committed } / { $quota } B

resources-gui-commitment-over = { $used } + { $reserved } = { $committed } / { $quota } B · COTA EXCEDIDA

resources-gui-count-capacity = Limites atuais de contagem: { $records } registros mantidos · { $anchors } âncoras de tarefas · { $requests } solicitações aceitas. As âncoras incluem os registros removidos. Desktop e terminal compartilham estes limites por perfil.

resources-gui-count-value = { $value } / { $maximum }

resources-gui-current-limits = Revisão atual r{ $revision }: { $summary }

resources-gui-draft-revision-value = Revisão do rascunho r{ $revision }

resources-gui-invalid-limits-help = Use números inteiros: de 1 a 64 tarefas, fluxos ou gravadores por volume e taxas de até 1 TiB/s em bytes/s. Deixe vazio ou use 0 para remover um limite de velocidade.

resources-gui-job-json = JSON das tarefas

resources-gui-job-json-bytes = JSON das tarefas (B)

resources-gui-labelled-value = { $label }: { $value }

resources-gui-last-limits = Últimos limites conhecidos r{ $revision }: { $summary }

resources-gui-ledger-bytes = Registro de retomada (B)

resources-gui-limits-reply-mismatch = A resposta não corresponde à revisão e aos seis valores enviados. A aplicação não foi confirmada. Confira os valores atuais e mantenha o rascunho.

resources-gui-limits-summary = Ativas: { $active } · Fluxos globais: { $global } · Fluxos/host: { $host } · Gravadores/volume: { $writers } · Velocidade global em bytes/s: { $global-rate } · Velocidade/host em bytes/s: { $host-rate }

resources-gui-metadata-bytes = Metadados (B)

resources-gui-observation-failed = Não foi possível atualizar o estado do daemon: { $error }. A última medição foi mantida e será consultada novamente. O rascunho dos limites foi preservado.

resources-gui-quota-comparison = Inicial: { $baseline } · Atual: { $current }

resources-gui-quota-reply-mismatch = A resposta não corresponde à revisão e às quatro cotas enviadas. A aplicação não foi confirmada. Confira as cotas atuais e mantenha o rascunho.

resources-gui-quota-revisions = Rascunho das cotas r{ $draft } · Medição { $current }

resources-gui-reservation-counts = Reservas ativas: { $active } · Admissões pendentes: { $pending } · Transições legadas: { $transitions } · Reservas de intenção legadas: { $intents }

resources-gui-revision-value = r{ $revision }

resources-gui-save-resources = Salvar recursos

resources-gui-storage-status-current = Medição de armazenamento r{ $revision } · atualizada com o estado do daemon.

resources-gui-storage-status-offline = Medição de armazenamento r{ $revision } · offline, a última medição conhecida pode estar desatualizada.

resources-gui-storage-status-stale = Medição de armazenamento r{ $revision } · estado atual indisponível, a última medição conhecida pode estar desatualizada.

resources-gui-strong-etag = ETag forte

resources-gui-waiting-for-confirmation = Aguardando confirmação…

resources-home-observation-current = Medição atual do daemon. Os resumos abaixo são da mesma medição.

resources-home-observation-last-known = Última medição válida conhecida. Ela ainda não foi atualizada e pode estar desatualizada. Os rascunhos foram mantidos.

resources-home-observation-unavailable = Ainda não há medições válidas do daemon. Conecte o perfil para consultar os resumos das configurações.

resources-home-observation-value-unavailable = Nenhuma medição válida

pc-gui-group = Controlar todos os downloads deste perfil

pc-gui-schedule-review = O agendamento precisa de revisão e novos inícios estão bloqueados. Revise ou desative o agendamento. As tarefas ativas mantêm o estado atual.

pc-gui-review-schedule = Revisar agendamento

pc-gui-pause-label = Pausar este perfil e aguardar as gravações pendentes

pc-gui-continue-label = Continuar apenas as tarefas pausadas por este perfil

pc-gui-refresh = Atualizar estado

pc-gui-scope = Escopo

pc-gui-scope-detail = Pausar impede novas execuções e aguarda que as tarefas ativas concluam as gravações pendentes. Continuar mantém na fila as tarefas salvas e preserva as pausas individuais. Downloads sem retomada segura não são reiniciados.

pc-gui-unknown-guidance = Atualize para conferir a mesma solicitação. Descartar o acompanhamento não cancela a operação no daemon.

pc-gui-discard = Descartar acompanhamento

pc-gui-unobserved = Perfil: aguardando medição

pc-gui-profile-state = Perfil: { $phase }

pc-gui-last-known = { $status } · último estado conhecido

pc-gui-receipt = { $action }: { $phase } · Solicitação { $request } · Revisão esperada { $revision }

pc-gui-cohort = Revisão { $revision } · Incluídas { $included } · Pendentes { $pending } · Pausadas { $paused } · Ignoradas { $skipped } · Retomadas { $continued }

appearance-title = Aparência
appearance-compact = Lista compacta
appearance-confirm-exit = Pedir confirmação ao fechar com transferências ativas
appearance-on = Sim
appearance-off = Não
appearance-saving = Salvando…
appearance-failed = Não foi possível salvar. Confira a conexão com o serviço e tente novamente.
appearance-close-remember = Lembrar e fechar
appearance-close-title = Fechar o Liquid?
appearance-close-info = As transferências continuarão em segundo plano. Abra este perfil novamente para consultá-las.
appearance-close-now = Fechar cliente
appearance-stay = Voltar
appearance-hint = Estas opções são compartilhadas entre o aplicativo e o terminal deste perfil.

activity-title = Transferências em andamento
activity-open = Abra uma categoria para consultar as tarefas.
activity-tools = F10 abre as ferramentas
activity-count = { $group } · { $count }
activity-recent = Transferências recentes
activity-history-error = Nem todo o histórico foi carregado.
activity-all = Ver tudo
activity-technical = Detalhes técnicos
activity-selected-files = Arquivos selecionados
