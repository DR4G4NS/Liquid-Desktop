## Cli. Missing translations use the English catalog.

cli-cmd-profiles = Gerenciar os perfis de transferência usados ao aceitar novas tarefas.

cli-cmd-profiles-list = Listar os perfis de transferência salvos.

cli-cmd-profiles-inspect = Mostrar os campos e a revisão de um perfil de transferência.

cli-cmd-profiles-create = Criar um perfil de transferência reutilizável.

cli-cmd-profiles-edit = Editar os campos selecionados de um perfil. As tarefas já aceitas mantêm suas opções.

cli-cmd-profiles-remove = Remover o perfil com o UUID e a revisão indicados.

cli-cmd-transfer-defaults = Consultar e alterar os valores padrão de transferência que podem ser herdados.

cli-cmd-transfer-defaults-get = Mostrar os valores padrão de transferência atuais e sua revisão.

cli-cmd-transfer-defaults-set = Atualizar os valores padrão de transferência indicados.

cli-cmd-options = Visualizar, aplicar ou redefinir as opções de uma tarefa parada.

cli-cmd-options-preview = Ver as opções efetivas e suas origens sem alterar a tarefa.

cli-cmd-options-apply = Aplicar as alterações à revisão consultada da tarefa.

cli-cmd-options-reset = Reaplicar os campos selecionados do perfil atual. Se nenhum campo for indicado, a tarefa permanece como está.

cli-cmd-links = Preparar, revisar e aceitar lotes de links.

cli-cmd-links-create = Preparar e salvar um lote sem iniciar downloads. Ler até oito arquivos UTF-8 ou usar - para ler da entrada padrão.

cli-cmd-links-list = Listar os lotes salvos neste perfil.

cli-cmd-links-inspect = Revisar as entradas, a seleção, os indícios de duplicação e os resultados com dados sensíveis ocultos.

cli-cmd-links-queue = Alterar a fila e as opções das linhas pendentes. As linhas já aceitas mantêm suas tarefas.

cli-cmd-links-edit = Editar o destino ou fornecer uma nova URL sem revelar a anterior.

cli-cmd-links-select = Selecionar ou desmarcar linhas pelo ID. Usar --all para incluir todo o lote consultado.

cli-cmd-links-submit = Aceitar as linhas selecionadas. Usar --hold para salvá-las sem iniciar a transferência ou --start para iniciá-la.

cli-cmd-links-remove = Remover os metadados do lote e preservar as tarefas e os arquivos associados.

cli-cmd-replace-source = Substituir a origem e recomeçar do zero, preservando o arquivo parcial e a referência SHA-256.

cli-cmd-renew-source = Retomar com um link renovado somente após verificar de novo que a representação do recurso é a mesma.

cli-cmd-policy = Editar os campos selecionados da política de uma tarefa parada ou na fila.

cli-cmd-mirrors = Substituir até quatro origens alternativas. Omitir todas as URLs para limpar a lista.

cli-cmd-limits = Consultar e alterar os limites compartilhados do perfil.

cli-cmd-limits-show = Mostrar os limites de recursos e de velocidade do perfil.

cli-cmd-limits-set = Aplicar os limites indicados e preservar os campos omitidos.

cli-cmd-storage = Consultar ou alterar as cotas lógicas de armazenamento por categoria.

cli-cmd-storage-quotas = Gerenciar os limites e as reservas de metadados do perfil.

cli-cmd-storage-quotas-show = Mostrar as cotas lógicas, os bytes usados e as reservas.

cli-cmd-storage-quotas-set = Atualizar as cotas lógicas em bytes. Reduzir uma cota mantém as reservas existentes.

cli-cmd-events = Acompanhar as alterações persistidas em NDJSON e sincronizar novamente quando o cursor expirar.

cli-cmd-daemon-stop = Solicitar o encerramento ordenado do daemon deste perfil.

cli-cmd-tui = Abrir o terminal interativo com Downloads, Links, Filas, Biblioteca, Configurações e Automações.

cli-arg-id = UUID do registro a consultar ou alterar.

cli-arg-batch = UUID do lote revisado.

cli-arg-revision = Revisão consultada do registro. Em caso de conflito, consulte novamente a revisão atual.

cli-arg-name = Nome a exibir nas interfaces.

cli-arg-directory = Diretório de destino das novas tarefas aceitas.

cli-arg-queue = UUID da fila de destino.

cli-arg-links-create-inherit-directory = Usar o diretório da fila e registrar as opções herdadas ao preparar o lote.

cli-arg-links-queue-inherit-directory = Substituir o diretório de cada linha pendente, inclusive as já editadas, mantendo os nomes dos arquivos.

cli-arg-inputs = Caminhos dos arquivos de links em UTF-8 ou apenas - para ler da entrada padrão.

cli-arg-output = Caminho do arquivo de destino.

cli-arg-url = URL HTTP ou HTTPS do recurso.

cli-arg-urls = Até quatro URLs de origens cuja equivalência possa ser verificada.

cli-arg-inherit-name = Usar o diretório herdado com este nome de arquivo.

cli-arg-options-reset-mode = Reaplicar o modo do perfil atual.

cli-arg-options-reset-streams = Reaplicar o limite de fluxos do perfil atual.

cli-arg-options-reset-rate = Reaplicar o limite de velocidade do perfil atual.

cli-arg-transfer-defaults-set-no-directory = Limpar o diretório padrão do perfil.

cli-arg-jobs-control-action = Ação a revisar ou aplicar à seleção.

cli-arg-jobs-list-state = Filtrar pelo estado da tarefa.

cli-arg-jobs-list-search = Nome literal ou UUID a pesquisar, com até 256 bytes.

cli-arg-jobs-list-queue = Filtrar pelo UUID da fila. Omitir para incluir todas as filas.

cli-arg-jobs-list-limit = Número máximo de registros por página, de 1 a 32.

cli-arg-jobs-list-cursor = Cursor JSON de uma página anterior. Mantenha o filtro, a busca, a fila e o tamanho da página.

cli-arg-row = ID da linha do lote.

cli-arg-links-select-value = Usar yes para selecionar as linhas ou no para desmarcá-las.

cli-arg-links-select-rows = IDs das linhas consultadas, separados por vírgulas.

cli-arg-links-select-all = Aplicar a seleção a todas as linhas consultadas.

cli-arg-links-submit-hold = Salvar as tarefas selecionadas sem iniciar as transferências.

cli-arg-links-submit-start = Iniciar as transferências das tarefas aceitas.

cli-arg-active-jobs = Limite do perfil para tarefas ativas, de 1 a 64. O valor inicial é 4.

cli-arg-global-streams = Número máximo de fluxos simultâneos neste perfil.

cli-arg-host-streams = Número máximo de fluxos simultâneos por host.

cli-arg-volume-writers = Número máximo de transferências que podem gravar simultaneamente no mesmo volume.

cli-arg-global-rate = Limite global de velocidade dos dados úteis, em bytes/s. Use 0 para remover o limite.

cli-arg-host-rate = Limite de velocidade dos dados úteis por host, em bytes/s. Use 0 para remover o limite.

cli-arg-job-json-bytes = Cota em bytes para as tarefas serializadas.

cli-arg-metadata-bytes = Cota em bytes para os metadados auxiliares.

cli-arg-ledger-bytes = Cota em bytes para os registros persistentes dos intervalos já gravados.

cli-arg-event-bytes = Cota em bytes para os eventos retidos.

cli-arg-events-after = Número de sequência do último evento processado.

cli-arg-events-format = Formato de saída dos eventos, ndjson.

cli-arg-events-once = Ler uma vez e sair.

cli-arg-tui-ascii = Usar caracteres e rótulos ASCII.

cli-arg-tui-screen-reader = Redesenhar cada tela principal por completo ao navegar com um leitor de tela.

cli-shell-usage = Uso:

cli-shell-commands = Comandos

cli-shell-arguments = Argumentos

cli-shell-options = Opções

cli-shell-help = Mostrar ajuda.

cli-shell-version = Mostrar a versão.

cli-shell-help-command = Mostrar ajuda do comando especificado.

cli-shell-default = [padrão: { $values }]

cli-shell-choices = [valores possíveis: { $values }]

cli-cmd-browser-plan = Ver uma prévia do registro do host neste perfil.

cli-cmd-browser-apply = Registrar o host usando o hash exato da prévia.

cli-cmd-browser-review-removal = Verificar a identidade da instalação que seria removida deste perfil.

cli-cmd-browser-remove = Remover a instalação do usuário que corresponde ao UUID revisado.

cli-arg-intake = Caminho absoluto de um diretório existente para os downloads do navegador.

cli-arg-browser-apply-plan = Hash SHA-256 retornado por browser plan para estas configurações.

cli-arg-installation-id = UUID retornado por browser review-removal neste perfil.

cli-input-preview-inherit = Use options apply/reset para herdar campos com uma prévia.

cli-input-choose-destination = Escolha um destino explícito ou um nome herdado.

cli-input-queue-required = Informe --queue para herdar campos.

cli-input-output-required = Informe --output.

cli-input-runtime = Não foi possível iniciar o ambiente de execução do cliente.

cli-input-destination-file = Informe um arquivo de destino.

cli-input-current-directory = Não foi possível determinar o diretório atual.

cli-input-hash = SHA-256 inválido.

cli-input-resource-unavailable = Recurso indisponível.

cli-input-changed-resource = O recurso HTTP ou o SHA-256 esperado mudou. Confira novamente o recurso encontrado.

cli-input-changed-preview = A prévia mudou. Revise a nova análise.

cli-input-selection-index = Seleção inválida. Use índices positivos a partir de 1.

cli-input-duplicate-index = Seleção duplicada. Inclua cada índice apenas uma vez.

cli-input-unknown-index = Índice desconhecido. Selecione um índice da prévia atual.

cli-parse-unknown-option = Argumento desconhecido.

cli-parse-unknown-command = Subcomando desconhecido.

cli-parse-command-required = Escolha um subcomando.

cli-parse-required = Informe os argumentos obrigatórios.

cli-parse-conflict = Esses argumentos não podem ser usados juntos.

cli-parse-value = Confira o valor e o número de entradas deste argumento.

cli-parse-suggestion = Você quis usar { $option }?

cli-parse-help = Use --help neste comando para ver as opções e os valores aceitos.

cli-cmd-appearance = Consultar ou alterar a densidade da lista e a confirmação de fechamento do perfil.
cli-arg-appearance-compact = Usar a lista compacta no aplicativo e no terminal.
cli-arg-appearance-confirm-exit = Pedir confirmação ao fechar com transferências ativas.
cli-appearance-conflict = Outro cliente alterou estas configurações. Confira os valores antes de salvar de novo.
cli-appearance-toggle = Tab Escolher   Enter / Espaço Alterar
