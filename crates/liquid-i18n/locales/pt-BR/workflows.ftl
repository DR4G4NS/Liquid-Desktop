## Workflows. Missing translations use the English catalog.

tools-workflows-op-rules = Regras configuradas

tools-workflows-op-rule = Inspecionar regra

tools-workflows-op-preview-extract = Preparar regra de extração

tools-workflows-op-preview-command = Preparar comando pós-download

tools-workflows-op-preview = Editar o fluxo de trabalho e ver a prévia

tools-workflows-op-save = Confirmar regra revisada

tools-workflows-op-apply = Aplicar a um arquivo publicado

tools-workflows-op-runs = Execuções do fluxo de trabalho

tools-workflows-op-inspect = Inspecionar execução

tools-workflows-op-password = Fornecer senha do arquivo compactado

tools-workflows-op-decide = Decidir como tratar o resultado da etapa

tools-workflows-field-rule = ID da regra (letras, números, hífen)

tools-workflows-field-revision = Revisão observada (0 para criar)

tools-workflows-field-enabled = Ativar regra após confirmação

tools-workflows-field-suffix = Sufixo de arquivo ou *

tools-workflows-field-origin = Origem exata, por exemplo, https://example.org

tools-workflows-field-directory = Diretório de origem exato

tools-workflows-field-queue = UUID da fila (especifique um diretório, uma origem ou uma fila)

tools-workflows-field-sample = UUID do artefato publicado para teste (opcional)

tools-workflows-field-extract-to = Pasta pai existente para arquivos extraídos

tools-workflows-field-parts = Número de partes do arquivo dividido (de .001 em diante)

tools-workflows-field-max-files = Número máximo de entradas extraídas

tools-workflows-field-max-bytes = Número máximo de bytes após a descompactação

tools-workflows-field-program = Executável confiável (caminho absoluto)

tools-workflows-field-arguments = Lista de argumentos em JSON. Coloque file, name, sha256 ou extracted entre chaves

tools-workflows-field-timeout = Tempo limite do comando em segundos

tools-workflows-field-destination = UUID do destino de upload (opcional)

tools-workflows-field-object-key = Chave do objeto remoto

tools-workflows-field-webhook = UUID do webhook final (opcional)

tools-workflows-field-review = Hash da prévia

tools-workflows-field-artifact = UUID do artefato publicado

tools-workflows-field-before = Cursor da página anterior (opcional)

tools-workflows-field-run = UUID da execução

tools-workflows-field-password = Senha de uso único

tools-workflows-field-decision = Decisão sobre o efeito da etapa

tools-workflows-state-queued = Na fila

tools-workflows-state-running = Em processamento

tools-workflows-state-parts = Aguardando a publicação das partes

tools-workflows-state-password = Senha do arquivo compactado necessária

tools-workflows-state-delivery = Aguardando confirmação do destino

tools-workflows-state-failed = A etapa falhou. O artefato baixado foi preservado.

tools-workflows-state-unknown = Resultado desconhecido. Confira os efeitos antes de tentar novamente.

tools-workflows-state-completed = Etapas concluídas

tools-workflows-state-aborted = Etapas interrompidas pelo usuário

tools-workflows-phase-extract = Extrair

tools-workflows-phase-command = Executar comando

tools-workflows-phase-upload = Enviar arquivo

tools-workflows-phase-notify = Notificar

tools-workflows-on = Regra ativada

tools-workflows-off = Regra desativada

tools-workflows-no-rules = Nenhuma regra ainda. Prepare uma regra e revise seus efeitos.

tools-workflows-no-runs = Nenhuma execução do fluxo de trabalho

tools-workflows-match = O artefato de exemplo atende aos critérios desta regra.

tools-workflows-miss = O artefato de exemplo está fora do escopo desta regra.

tools-workflows-edit = Editar esta regra

tools-workflows-more = Ver execuções anteriores

tools-workflows-refresh = Atualizar estado

tools-workflows-retry = Tentar esta etapa novamente

tools-workflows-accept = Aceitar o efeito após conferi-lo

tools-workflows-abort = Interromper as etapas restantes

tools-workflows-line-rule = Regra · { $value }

tools-workflows-line-revision = Revisão · { $value }

tools-workflows-line-suffix = Sufixo · { $value }

tools-workflows-line-origin = Origem · { $value }

tools-workflows-line-dir = Diretório de origem · { $value }

tools-workflows-line-queue = Fila · { $value }

tools-workflows-line-target = Pasta de extração · { $value }

tools-workflows-line-parts = Partes · { $value }

tools-workflows-line-files = Máximo de entradas · { $value }

tools-workflows-line-bytes = Máximo de bytes · { $value }

tools-workflows-line-program = Executável · { $value }

tools-workflows-line-args = Argumentos · { $value }

tools-workflows-line-time = Tempo limite (s) · { $value }

tools-workflows-line-pin = SHA-256 do executável · { $value }

tools-workflows-line-destination = Destino do upload · { $value }

tools-workflows-line-key = Objeto remoto · { $value }

tools-workflows-line-hook = Webhook · { $value }

tools-workflows-line-stages = Ordem · { $value }

tools-workflows-line-review = Hash da prévia · { $value }

tools-workflows-line-run = Execução · { $value }

tools-workflows-line-artifact = Artefato · { $value }

tools-workflows-line-stage = Etapa · { $value }

tools-workflows-line-code = Motivo · { $value }

tools-workflows-op-prune = Remover o histórico de fluxos de trabalho encerrados

tools-workflows-field-keep-days = Dias de retenção. Publicações na fila anteriores a esse período não passarão pela automação

tools-workflows-line-pruned-runs = Execuções encerradas removidas · { $value }

tools-workflows-line-pruned-artifacts = Referências a artefatos removidas · { $value }

tools-workflows-line-cutoff = Data de corte da automação (ms Unix) · { $value }

tools-workflows-op-artifacts = Artefatos publicados

tools-workflows-no-artifacts = Nenhum artefato publicado

tools-workflows-line-source = Arquivo publicado · { $value }

tools-workflows-line-sha = SHA-256 · { $value }

tools-workflows-preview-sample = Prévia com · { $value }

tools-workflows-apply-sample = Aplicar a · { $value }

tools-workflows-select-artifact = Escolher um artefato publicado
