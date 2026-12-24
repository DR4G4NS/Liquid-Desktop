## Library. Missing translations use the English catalog.

library-common-cursor-stale = A Biblioteca mudou. Volte à primeira página mantendo a busca. ({ $code })

library-common-invalid-query = Confira a consulta. A busca aceita até 256 bytes e as páginas devem ter de 1 a 32 registros. ({ $code })

library-common-conflict = O registro mudou. Consulte a revisão atual antes de confirmar outra ação. ({ $code })

library-common-retired = O registro foi removido. A aceitação foi preservada e o arquivo não foi excluído. ({ $code })

library-common-not-found = Este registro não existe. Atualize a Biblioteca e selecione outro UUID. ({ $code })

library-common-not-retirable = Esta tarefa ainda pode ser executada ou recuperada. Só é possível remover registros concluídos ou cancelados que não tenham um processo de transferência ativo. ({ $code })

library-common-not-in-library = O registro não corresponde a este filtro da Biblioteca. Consulte o estado atual. ({ $code })

library-common-invalid-path = Este local não é compatível. Confira o caminho absoluto e o tipo. ({ $code })

library-common-missing = O arquivo ou diretório não está mais disponível. Restaure o local ou confira o destino. ({ $code })

library-common-access-denied = Não é possível acessar o local. Confira as permissões antes de solicitar outra ação. ({ $code })

library-common-artifact-unavailable = Não foi possível verificar o local. Confira o arquivo e seu diretório. ({ $code })

library-common-artifact-changed = O objeto atual mudou. Inspecione-o antes de abrir. O conteúdo não foi verificado. ({ $code })

library-common-not-published = Nenhum arquivo publicado tem dados de identificação suficientes. Abrir o diretório é uma ação separada. ({ $code })

library-common-local-busy = Há uma ação local pendente. Aguarde o resultado sem repeti-la. ({ $code })

library-common-local-unavailable = O processo de ações locais está indisponível. A solicitação de abertura pendente pode já ter sido enviada. Não tente novamente de forma automática. ({ $code })

library-common-local-unsupported = A abertura nativa não foi validada nesta plataforma. Use a verificação sem abertura ou consulte o local no inspetor. ({ $code })

library-common-local-rejected = O sistema não aceitou a ação. Confira o local antes de solicitá-la novamente. ({ $code })

library-common-local-service-unavailable = O serviço da área de trabalho para esta ação não está disponível. Confira o portal da área de trabalho ou o gerenciador de arquivos da sua sessão. ({ $code })

library-common-local-cancelled = O portal da área de trabalho cancelou a solicitação. Repita-a apenas se quiser abrir o arquivo ou diretório. ({ $code })

library-common-local-outcome-unknown = A confirmação da área de trabalho foi perdida. Antes de repetir a solicitação, verifique se algum aplicativo abriu. O Liquid não tentará novamente de forma automática. ({ $code })

library-common-public-diagnostic = { $guidance }
    Mensagem pública: { $message }
    Ação pública: { $action }
    { $notice }

library-common-completed = Concluído

library-common-history = Histórico

library-common-date-not-recorded = Data não registrada

library-common-date-unavailable = Data fora do intervalo compatível

library-common-recorded-utc = { $date } UTC

library-common-open-file = Abrir arquivo

library-common-reveal-file = Mostrar arquivo na pasta

library-common-open-directory = Abrir diretório

library-common-probe = Verificar sem abrir

library-common-dispatch = Enviar ao sistema

library-common-validated = Validação feita sem abrir aplicativos. O conteúdo não foi verificado.

library-common-submitted = Enviado ao sistema. A abertura não foi confirmada e o conteúdo não foi verificado.

library-common-receipt = Registro removido: { $id } r{ $previous } → r{ $revision } · sequência { $sequence }

library-common-receipt-scope = Comprovante de operação sem tarefa executável nem local de arquivo. Consultá-lo não inicia downloads nem abre aplicativos.

library-common-local-result = Ação local: { $id } r{ $revision } · { $action } · { $mode }

library-cli-page = Biblioteca r{ $revision }: { $first }–{ $last } / { $total }

library-cli-row = { $id } | { $state } | { $name }

library-cli-older = Cursor dos registros anteriores: { $cursor }

library-cli-newer = Cursor dos registros mais recentes: { $cursor }

library-cli-transport = A resposta não foi confirmada. Atualize os mesmos resultados antes de tentar novamente. Diagnóstico técnico: { $detail }

library-cli-local-pending = A ação local está sem resultado confirmado e pode já ter sido enviada ao sistema. Não a repita automaticamente.

library-cli-artifact-target = Local observado: { $id } r{ $revision }: { $path }

library-cli-help-about = Consultar a Biblioteca e o histórico e solicitar ações locais explícitas.

library-cli-help-list = Arquivos concluídos. --history inclui tarefas canceladas, com falha ou interrompidas.

library-cli-help-inspect = Consultar o registro ou o comprovante de remoção sem abrir arquivos.

library-cli-help-retire = Remover apenas o registro, preservando o arquivo e a identidade de sua aceitação.

library-cli-help-open = Solicitar a abertura do arquivo publicado. --probe apenas verifica.

library-cli-help-locate = Solicitar que o sistema mostre o arquivo publicado na pasta. --probe apenas verifica.

library-cli-help-open-directory = Solicitar a abertura do diretório de destino independentemente da abertura do arquivo.

library-cli-help-id = UUID exato do registro.

library-cli-help-revision = Revisão consultada, indicada explicitamente. Nunca é substituída automaticamente.

library-cli-help-history = Incluir registros cancelados, com falha e interrompidos.

library-cli-help-search = Nome ou UUID completo. Um UUID removido retorna apenas seu comprovante técnico.

library-cli-help-limit = Tamanho de página entre 1 e 32.

library-cli-help-cursor = Cursor JSON retornado pela Biblioteca para registros anteriores ou mais recentes. Mantém a busca, o filtro e o tamanho da página.

library-cli-help-probe = Verificar sem abrir aplicativos nem verificar o conteúdo do arquivo.

library-gui-finish-pending = Conclua a ação pendente ou mantenha o registro na confirmação atual antes de consultar outro comprovante.

library-gui-reconnected = Conexão restabelecida. Atualize a Biblioteca antes de outra ação. A busca, a confirmação e a posição foram mantidas.

library-gui-retired = Registro removido. Os arquivos finais e parciais foram preservados. Atualize os resultados para continuar.

library-gui-unknown-size = Tamanho desconhecido

library-gui-record = Registro da Biblioteca

library-gui-back-results = Voltar aos resultados

library-gui-receipt-limit = Este comprovante preserva a identidade da operação. Não há tarefa executável nem local de arquivo associado. Consultá-lo não inicia outro download.

library-gui-select-record = Selecione um registro.

library-gui-unknown = Desconhecido

library-gui-integrity-history = A publicação e a integridade registradas referem-se ao momento da publicação. O exame do arquivo atual valida sua identidade e seu tamanho sem recalcular nem verificar o conteúdo.

library-gui-open-file = Abrir arquivo

library-gui-reveal-file = Mostrar arquivo na pasta

library-gui-probe-file = Verificar identidade e tamanho

library-gui-open-directory = Pasta de destino

library-gui-retire = Remover registro…

library-gui-confirm-retirement = Confirmar remoção do registro

library-gui-retirement-scope = Os arquivos finais e parciais são preservados, assim como as solicitações originais do lote, os comprovantes e as chaves aceitas. O WAL e os backups anteriores não são apagados de forma segura.

library-gui-retire-keep-files = Remover este registro e manter os arquivos

library-gui-keep-record = Manter registro

library-gui-verification-none = Não foi fornecida uma referência externa. Uma impressão digital local não comprova autenticidade.

library-gui-verification-pending = A comparação com a referência não foi concluída na época da publicação.

library-gui-verification-matched = A referência fornecida coincidiu na publicação. Isso não comprova o conteúdo atual nem a autenticidade.

library-gui-verification-mismatch = A referência não coincidiu. O arquivo não foi publicado como arquivo completo verificado.

library-gui-file-validated-directory = A pasta de destino foi verificada. Nenhum conteúdo de arquivo foi verificado e nenhuma solicitação de abertura foi enviada ao sistema.

library-gui-file-validated = A identidade e o tamanho atuais foram conferidos. O conteúdo não foi verificado e nenhuma solicitação de abertura foi enviada ao sistema.

library-gui-file-submitted = O sistema aceitou a solicitação explícita. Isso não confirma que um aplicativo tenha aberto ou mostrado o arquivo. O conteúdo não foi verificado.

library-gui-workspace = Biblioteca

library-gui-heading = Biblioteca e histórico

library-gui-search-label = Buscar por nome ou UUID, até 256 bytes

library-gui-refresh = Atualizar

library-gui-search-help = Busque por nome ou UUID completo e pressione Enter ou Atualizar. Um UUID cujo registro foi removido mostra apenas o comprovante. Até 32 registros por página. Datas históricas ausentes ficam em branco.

library-gui-query-draft = Os resultados ainda não refletem a busca editada.

library-gui-catalog-stale = Estes são os últimos resultados conhecidos ou houve alterações. Atualize a partir da primeira página. A busca e a posição são mantidas até a chegada de uma resposta válida.

library-gui-local-pending = Ação local pendente. Enquanto aguarda o resultado, o Liquid não enviará outra solicitação de ativação.

library-gui-command-pending = Aguardando a resposta do daemon. A consulta e o registro selecionado são mantidos.

library-gui-local-slow = O sistema está demorando. A ação continua pendente. Mudar de seção não cancela nem repete a ação.

library-gui-results = Resultados da biblioteca

library-gui-empty = Nenhum registro nestes resultados. Altere o filtro ou a busca e atualize.

library-gui-receipt-help = Comprovante técnico. Nenhuma tarefa executável nem localização de arquivo foi mantida. Altere a busca para examinar outro registro.

library-gui-first = Primeira página

library-gui-previous = Anterior

library-gui-next = Avançar

library-gui-file-scope = A resposta local não corresponde à ação solicitada. Confira o resultado antes de repetir a ativação.

library-gui-page-scope = A resposta da biblioteca não corresponde à consulta e à página solicitadas. Atualize a primeira página. Os resultados anteriores são mantidos.

library-gui-retirement-scope-error = O comprovante não corresponde ao registro confirmado. Examine esse UUID antes de decidir se deseja remover outro registro.

library-gui-artifact-scope = O destino recebido não corresponde ao registro selecionado. Atualize a biblioteca antes de executar outra ação local.

library-gui-unavailable = Estes resultados ainda não foram lidos. Conecte-se ao daemon e selecione Atualizar.

library-gui-page-empty = 0 / { $total } · r{ $revision }

library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }

library-gui-row-title = { $name } · { $state } · { $size }

library-gui-record-identity = { $name } · { $id } r{ $revision }

library-gui-retirement-identity = Remover registro “{ $name }” · { $id } r{ $revision }

library-gui-history-order = Ordem no histórico: { $order } · { $date }

library-gui-value = { $value }

library-gui-destination = Destino: { $path }

library-gui-recorded-size = Tamanho registrado: { $size }

library-gui-hash-completion = SHA-256 na conclusão: { $hash }

library-gui-hash-reference = SHA-256 de referência: { $hash }

library-gui-receipt = Registro removido · { $id } · r{ $previous } → r{ $revision } · comprovante { $sequence }

library-tui-help-pending = Aguardando a operação, sem repetir a ação
    Ctrl+C/q Sair do cliente sem cancelar no sistema

library-tui-help-search = Enter Buscar por nome ou UUID Esc Manter texto
    Durante a digitação, h e vírgula inserem os próprios caracteres

library-tui-help-list = / Buscar t Filtrar n Mais antigos b Mais recentes
    Enter Examinar o Abrir f Localizar d Pasta x Remover
    r Atualizar primeira página Esc Voltar , Configurações

library-tui-help-receipt = / Buscar por nome ou UUID r Atualizar t Filtrar
    Cima/Baixo Rolar Esc Voltar , Configurações
    Comprovante da operação, somente leitura

library-tui-help-inspect = Cima/Baixo Rolar o Abrir f Localizar d Pasta
    x Remover r Atualizar Esc Biblioteca , Configurações

library-tui-help-retire = x Confirmar remoção do registro
    Esc/Enter Manter registro Cima/Baixo Rolar

library-tui-help-local = Tab Modo/Enviar/Voltar Espaço Mudar modo
    Cima/Baixo Detalhes Enter Escolher Esc Voltar

library-tui-help-diagnostic = Cima/Baixo Rolar · v/Esc/Enter Voltar sem aplicar

library-tui-diagnostic-title = Diagnóstico da biblioteca, contexto preservado

library-tui-diagnostic-open = v Ver diagnóstico completo e manter o contexto

library-tui-search-label = Buscar por nome ou UUID

library-tui-query = { $filter } | { $search }

library-tui-draft-search = Busca em edição: { $search }{ $cursor }

library-tui-page-range = r{ $revision } { $first }–{ $last } de { $total } registros{ $stale }

library-tui-refresh-required = (atualização necessária)

library-tui-no-records = Nenhum registro correspondente. t altera o filtro.

library-tui-loading = Carregando registros da biblioteca…

library-tui-record-retired = Registro removido

library-tui-receipt-revisions = Revisão r{ $previous } → r{ $revision }

library-tui-receipt-sequence = Sequência do comprovante: { $sequence }

library-tui-receipt-identity = Este comprovante preserva a identidade de uma operação aceita.

library-tui-receipt-no-location = Ele não contém tarefas executáveis nem a localização de arquivos.

library-tui-receipt-no-effects = Examinar o comprovante não inicia downloads nem abre aplicativos.

library-tui-receipt-other-query = Busque por nome ou UUID completo para examinar outro registro.

library-tui-bytes = Bytes recebidos: { $received } · Total em bytes: { $total }

library-tui-unknown = desconhecido

library-tui-history-order = Posição no histórico: { $ordinal } · Data: { $date }

library-tui-historical-evidence = A publicação e os hashes documentam o estado anterior.

library-tui-action-identity-check = A presença e a identidade atuais são verificadas quando você solicita a ação.

library-tui-no-content-recheck = Abrir ou verificar o arquivo não repete a validação do conteúdo.

library-tui-local-hash = SHA-256 local: { $hash }

library-tui-reference-hash = SHA-256 de referência: { $hash }

library-tui-unavailable = indisponível

library-tui-not-supplied = não informado

library-tui-verification = Verificação histórica: { $verification }

library-tui-retire-title = Remover o registro da biblioteca?

library-tui-retire-file-kept = O arquivo baixado será mantido.

library-tui-retire-keys-kept = As linhas de lote aceitas e as identidades das solicitações são mantidas.

library-tui-retire-no-erasure = Não é uma exclusão segura. Backups anteriores e o WAL podem reter o histórico.

library-tui-retire-confirm = [ x Remover este registro ]

library-tui-retire-back = Esc/Enter mantém o registro.

library-tui-local-identity = A identidade histórica é verificada para ações sobre o arquivo.

library-tui-local-unverified = O conteúdo atual não é verificado.

library-tui-local-mode = Modo: { $mode }

library-tui-probe-submit = [ Somente verificar, sem abrir aplicativos ]

library-tui-dispatch-submit = [ Enviar ao sistema ]

library-tui-local-back = [ Voltar e manter o registro ]

library-tui-probe-result = Validação concluída sem abrir aplicativos. O conteúdo atual não foi verificado.

library-tui-dispatch-result = Solicitação enviada ao sistema. A abertura não foi confirmada e o conteúdo atual não foi verificado.

library-tui-local-delayed = Ação local demorada, possivelmente já enviada. Aguarde sem repetir a ação.

library-tui-retired-notice = Registro removido: { $id } r{ $revision }. O arquivo foi mantido. Atualize a primeira página.

library-tui-page-mismatch = Confirmação inesperada da página da biblioteca. Atualize a primeira página.

library-tui-retirement-mismatch = Comprovante de remoção inesperado. Mantenha a seleção atual e examine o resultado antes de tentar novamente.

library-tui-target-mismatch = Destino do arquivo inesperado. Atualize o registro da biblioteca.

library-tui-local-mismatch = Resultado inesperado da ação local. Examine-o antes de executar outra ação.

library-tui-no-published-file = Nenhum arquivo publicado com identidade registrada no histórico. Para abrir a pasta de destino, use a ação separada (d).

library-tui-search-limit = A busca aceita até 256 bytes e não permite caracteres de controle.

library-tui-cannot-retire = Só é possível remover registros concluídos ou cancelados sem um executor ativo. Cancele primeiro o trabalho recuperável.

library-tui-technical = Não foi possível concluir a operação. Mantenha a seleção atual e examine o resultado antes de tentar novamente. Detalhe técnico, possivelmente abreviado: { $detail }

library-cli-cursor-too-long = O cursor excede 1024 bytes. Use o cursor JSON retornado pela biblioteca.

library-cli-cursor-invalid = Use o cursor JSON retornado pela biblioteca e mantenha a busca, o filtro e o tamanho da página.

library-common-diagnostic-scroll = Cima/Baixo Rolar | F5 Examinar o mesmo UUID | Esc Voltar

library-gui-archive-empty = Os downloads concluídos aparecerão aqui.

library-gui-history-empty = Ainda não há downloads no histórico.
