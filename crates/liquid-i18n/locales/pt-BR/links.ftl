## Links. Missing translations use the English catalog.

links-common-conflict = O lote mudou. Atualize a revisão, mantenha o rascunho e confirme novamente. ({ $code })

links-common-invalid-batch = Confira o nome, a pasta e a lista. O limite é de 64 KiB e 128 linhas não vazias. ({ $code })

links-common-invalid-url = Use um link HTTP ou HTTPS direto sem credenciais na URL. Revise a linha antes de aceitar. ({ $code })

links-common-invalid-edit = Não foi possível aplicar a edição. Atualize o lote e revise as linhas pendentes. ({ $code })

links-common-unavailable = O lote não está mais disponível. Atualize a lista. Os trabalhos aceitos foram preservados. ({ $code })

links-common-capacity = Foi atingido o limite de lotes ou de solicitações retidas. Revise os lotes salvos antes de criar outro. ({ $code })

links-common-entry-accepted = Esta linha já tem um trabalho aceito. Abra-o para controlá-lo. A captura original é preservada. ({ $code })

links-common-empty-selection = Selecione ao menos uma linha pendente antes de aceitar o lote. ({ $code })

links-common-destination-conflict = Várias entradas usam o mesmo destino. Renomeie ou desmarque uma delas. Os arquivos existentes são preservados. ({ $code })

links-common-reference = Não foi possível identificar a referência aceita. Atualize o lote sem criar um trabalho substituto. ({ $code })

links-common-queue-unavailable = A fila não está mais disponível. Escolha outra e revise as opções antes de aplicar. ({ $code })

links-common-input-selection = Selecione de 1 a 8 arquivos de texto UTF-8.

links-common-input-path = Selecione um arquivo com um caminho mais curto (até 4096 bytes).

links-common-input-regular = Selecione um arquivo comum. Não é possível importar pastas, links simbólicos, dispositivos ou pipes.

links-common-input-size = A entrada excede 64 KiB. Divida o arquivo ou a seleção.

links-common-input-utf8 = Salve a lista como texto UTF-8. Um BOM inicial é aceito.

links-common-input-controls = Use um link por linha. Os únicos caracteres de controle aceitos são CR e LF.

links-common-input-lines = A entrada excede 128 linhas não vazias. Divida a lista.

links-common-input-empty = Nenhuma linha contém um link. Escolha outra lista.

links-common-input-read = Não foi possível ler toda a entrada sem alterações. Verifique o acesso e tente novamente.

links-common-input-cancelled = Importação cancelada.

links-common-input-busy = Uma importação está sendo concluída. Aguarde antes de iniciar outra.

links-common-input-file = Arquivo { $index }: { $message }

links-common-status-accepted = Salvo na fila

links-common-status-started = Início aceito

links-common-status-already-accepted = Já aceito

links-common-status-rejected = Rejeitado

links-common-duplicate-url = Mesma URL de entrada, caractere por caractere

links-common-duplicate-destination = Mesmo destino

links-common-duplicate-entry = linha { $id }

links-common-duplicate-job = trabalho { $id }

links-common-duplicate = { $kind }: { $target }

links-common-public-diagnostic = { $guidance }
    Mensagem pública: { $message }
    Ação de recuperação: { $action }
    { $notice }

links-common-diagnostic-abbreviated = Diagnóstico público abreviado. O registro privado foi preservado.

links-cli-input = { $message } ({ $code })

links-cli-queue-required = Informe --queue para personalizar as opções do lote.

links-cli-invalid-directory = Diretório inválido.

links-cli-directory-choice = Informe --directory ou --inherit-directory.

links-cli-directory-required = Informe --directory.

links-cli-input-worker = Não foi possível ler a entrada dentro do limite. Verifique o acesso e tente novamente.

links-cli-edit-required = Informe --output ou --url.

links-cli-list-empty = Nenhum lote. Use links create ou abra Links na TUI.

links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }

links-cli-batch = { $id }  r{ $revision }  { $name }

links-cli-snapshot = Estado do lote: { $queue } r{ $revision } / { $mode } / { $streams } / { $origin }

links-cli-directory = Pasta: { $path }

links-cli-retired = Aceite retirado: { $id } r{ $revision }. A captura original foi preservada. Não há trabalho atual.

links-cli-pending-options-only = A configuração atual do lote descreve apenas entradas pendentes. As opções anteriores de um trabalho não podem ser inferidas.

links-cli-pending-queue = Fila aplicada à linha pendente: { $queue } / { $priority }

links-cli-origins = Política: { $policy }. Pasta: { $directory }

links-cli-entry = { $id } [{ $selected }] { $name }  { $source }

links-cli-size-unknown = Tamanho desconhecido

links-cli-size = Tamanho observado em bytes: { $bytes }

links-cli-job = Trabalho aceito: { $id }

links-cli-current = Trabalho atual: { $id } r{ $revision } / { $state }

links-cli-current-options = Opções atuais: { $mode } / { $streams } / { $rate }

links-cli-current-queue = Fila atual: { $queue } / { $priority }

links-cli-current-unavailable = As opções atuais estão indisponíveis. A captura original não permite determiná-las.

links-cli-result = Linha { $id }: { $status }

links-cli-removed = Lote removido. Trabalhos e arquivos preservados: { $id }

links-cli-capture-path = Destino da captura original: { $path }

links-cli-current-path = Destino atual: { $path }

links-cli-pending-path = Destino da linha pendente: { $path }

links-gui-one-link-per-line-pasting-does-not-start-downloads = Um link por linha. Colar links não inicia downloads.

links-gui-package-name = Nome do lote

links-gui-existing-destination-directory = Pasta de destino existente

links-gui-utf-8-file-path = Caminho do arquivo UTF-8

links-gui-leave-empty-to-keep-the-private-link = Deixe vazio para manter o link privado

links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = O lote aceita até 64 KiB de texto sem caracteres NUL. Reduza a entrada.

links-gui-batch-prepared-for-review-no-downloads-have-been-started = Lote preparado para revisão. Nenhum download foi iniciado.

links-gui-review-changes-saved = Alterações da revisão salvas.

links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = Opções das entradas pendentes salvas. Os trabalhos aceitos mantêm suas configurações.

links-gui-batch-restored-from-the-daemon = Lote restaurado a partir do daemon.

links-gui-batch-removed-jobs-and-files-are-kept = Lote removido. Trabalhos e arquivos preservados.

links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = O daemon não retornou a revisão esperada. Recarregue o lote.

links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = Aguarde a operação atual ou salve ou descarte a edição antes de importar. A captura foi preservada.

links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = Selecione até 8 arquivos UTF-8 de links. Nenhum arquivo foi carregado.

links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = Lendo arquivos em segundo plano. A importação prepara o texto. A revisão salva o lote.

links-gui-enter-a-utf-8-file-path-with-one-link-per-line = Informe o caminho para uma lista de links UTF-8 ou um arquivo Metalink 4.

links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = Confirme ou cancele as opções do lote antes de importar. A captura foi preservada.

links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = Salve ou descarte a edição da entrada antes de importar. A captura foi preservada.

links-gui-import-utf-8-link-files = Importar arquivos de links UTF-8

links-gui-could-not-open-the-picker-use-enter-path-to-load-a = Não foi possível abrir o seletor. Use «Informar caminho» para carregar um arquivo.

links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = Importação cancelada. Você pode editar a captura. Se o sistema ainda estiver concluindo a leitura, aguarde antes de importar novamente.

links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = A captura mudou durante a leitura. A edição foi preservada. Importe novamente para revisá-la.

links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = Conclua a solicitação ou salve ou descarte a edição atual antes de colar outro lote. A captura anterior foi preservada.

links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = A captura existente usa outra fila, herança ou política e foi preservada. O texto recebido não foi salvo. Revise a captura ou limpe o texto e copie e cole os links de novo com as opções de adição.

links-gui-paste-prepared-for-review-the-single-download-form-is-kept = Texto colado pronto para revisão. O formulário de download individual foi preservado.

links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = A captura combinada excede 64 KiB. A entrada anterior foi preservada. Reduza ou substitua o texto em Links.

links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = A entrada tem alterações não salvas. Salve ou descarte a edição antes de sair.

links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = Informe os links, o nome do lote e uma pasta existente. O texto aceita até 64 KiB.

links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = Não há mais entradas pendentes ou a identidade do lote mudou. A seleção editada foi preservada. Nada foi aplicado.

links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = Seleção local preservada. A revisão fixará os valores no daemon. Nenhum download começou.

links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = O lote mudou durante a seleção. Reabra e revise novamente. Nenhuma opção foi aplicada.

links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = Escolha Geral ou outra fila para reconfigurar. A revisão anterior foi preservada.

links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = A confirmação não corresponde mais ao lote ou não há entradas pendentes. Revise novamente.

links-gui-save-or-discard-the-edit-before-changing-entries = Salve ou descarte a edição antes de mudar de entrada.

links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = Informe um nome de arquivo sem separadores e uma pasta existente. O daemon verificará o destino.

links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = Salve ou descarte a edição da entrada antes de aceitar o lote.

links-gui-save-or-discard-the-edit-before-removing-the-batch = Salve ou descarte a edição antes de remover o lote.

links-gui-custom-policy-for-pending-entries = Política personalizada para entradas pendentes

links-gui-stream-ceiling-1-64 = Máximo de fluxos (1–64)

links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = Taxa em bytes/s (vazio ou 0 para não definir limite próprio)

links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = A política personalizada está incompleta ou é inválida. Corrija os campos antes de confirmar.

links-gui-custom-policy = Política personalizada

links-gui-confirm-pending-entry-options = Confirmar opções das entradas pendentes

links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = Outro cliente mudou o lote. Mantenha as opções anteriores, recarregue a revisão e escolha novamente. Esta confirmação não será aplicada.

links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = As pastas de TODAS as entradas pendentes serão SUBSTITUÍDAS, inclusive as personalizadas. Os nomes dos arquivos são preservados. As entradas aceitas e seus arquivos mantêm os valores atuais.

links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = O destino e sua origem são preservados em TODAS as linhas. Só mudam a fila, a prioridade e a política das entradas pendentes.

links-gui-no-directory-choose-again = Sem pasta. Escolha novamente.

links-gui-keep-previous-options = Manter opções anteriores

links-gui-refresh-revision-preview-keep-fields = Atualizar a revisão e a prévia mantendo os campos

links-gui-import-files = Importar arquivos…

links-gui-enter-path = Informar caminho

links-gui-append-to-capture = Acrescentar à captura

links-gui-replace-capture = Substituir captura

links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = Importe listas de links em UTF-8 ou um documento Metalink 4. O limite é de 64 KiB e 128 entradas.

links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = Quando o carregamento termina com sucesso, o texto da captura é substituído. Em caso de cancelamento ou erro, o texto anterior é preservado.

links-gui-link-file = Arquivo de links

links-gui-load-file = Carregar arquivo

links-gui-no-directory = Sem pasta

links-gui-destination-directory = Pasta de destino

links-gui-prepare-a-batch = Preparar um lote

links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = Cole um link por linha, até 128 entradas e 64 KiB. A revisão salva o rascunho sem iniciar downloads. Os tamanhos ainda são desconhecidos.

links-gui-package = Lote

links-gui-batch-links-one-per-line = Links do lote, um por linha

links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = O texto colado excede 64 KiB ou contém NUL. Nada foi inserido. Reduza o texto.

links-gui-review-batch = Revisar lote

links-gui-batch-queue-and-inheritance = Fila e herança do lote…

links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = A fila, o perfil de transferência ou a configuração global mudou. Solicite uma nova prévia. O texto, o nome, a pasta e a chave de nova tentativa foram preservados.

links-gui-saved-batches = Lotes salvos

links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = Os lotes preparados aparecem aqui e podem ser reabertos por qualquer cliente deste perfil.

links-gui-reopen = Reabrir

links-gui-record-not-observed-reload = Registro ainda não observado. Recarregue.

links-gui-unknown-size = Tamanho desconhecido

links-gui-edit = Editar

links-gui-batch-entries = Entradas do lote

links-gui-edit-selected-entry = Editar entrada selecionada

links-gui-back-to-entries = Voltar às entradas

links-gui-invalid-origin-correct-this-entry-s-link = Origem inválida. Corrija o link desta entrada.

links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = As coincidências são literais. O conteúdo pode ser diferente. É possível manter as duas entradas em destinos diferentes. Nenhuma é ignorada automaticamente.

links-gui-replace-link-optional = Substituir link (opcional)

links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = Deixe vazio para manter o link privado. O daemon valida o link substituto. Aqui aparece apenas a origem atual.

links-gui-save-entry-changes = Salvar alterações da entrada

links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = Há alterações não salvas. O aceite do lote usa apenas a revisão salva.

links-gui-discard-local-edit = Descartar edição local

links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = O registro do trabalho foi retirado. Os campos mostram a captura original salva no lote. Os arquivos foram preservados. Este recibo não inicia nem recupera um trabalho.

links-gui-view-receipt-in-library = Ver recibo na Biblioteca

links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = Esta entrada já tem um trabalho. Alterar a revisão do lote não modifica nem duplica o arquivo.

links-gui-open-job-in-downloads = Abrir trabalho em Downloads

links-gui-job-record = Registro do trabalho

links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = Inspecione o trabalho pelo UUID ou recarregue o lote para obter o registro atual. A captura foi preservada. Nenhum outro download será iniciado.

links-gui-batches-new = Lotes / novo

links-gui-save-or-discard-the-edit-before-returning-to-batches = Salve ou descarte a edição antes de voltar aos lotes.

links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = Estas opções estão salvas. Alterar uma fila não muda o lote. Reconfigurar aplica uma nova revisão apenas às entradas pendentes.

links-gui-select-all = Selecionar tudo

links-gui-deselect-all = Desmarcar tudo

links-gui-remove-batch = Remover lote…

links-gui-reconfigure-pending-queue-and-options = Reconfigurar a fila e as opções das entradas pendentes…

links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = Outro cliente alterou o lote. As edições locais foram preservadas. Recarregar substitui esses campos pelos valores da revisão atual.

links-gui-confirm-remove-this-batch = Confirmar remoção deste lote

links-gui-keep-batch = Manter lote

links-gui-save-selected-in-queue = Salvar selecionados na fila

links-gui-add-and-start-selected = Adicionar e iniciar selecionados

links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = Salvar mantém as novas entradas sem iniciá-las. Adicionar e iniciar também inicia os trabalhos correspondentes já aceitos em espera. Os demais trabalhos aceitos não são reiniciados.

links-gui-links-and-batches = Links e lotes

links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = Aguardando confirmação do daemon. A solicitação foi preservada. Aguarde antes de enviar outra operação.

links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = Leitura local em andamento. Você pode abrir Downloads e controlar os trabalhos. A captura é preservada até o fim da leitura.

links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = O sistema está concluindo a leitura cancelada. Você pode editar a captura. Aguarde o término para importar de novo.

links-gui-cancel-read = Cancelar leitura

links-gui-retry-the-same-request = Repetir a mesma solicitação

links-gui-pending-entry-options = Opções das entradas pendentes

links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = Geral · opções explícitas salvas para entradas pendentes. As opções anteriores dos trabalhos aceitos não podem ser verificadas aqui.

links-gui-review-updated = Revisão atualizada.

links-gui-included = incluído

links-gui-excluded = excluído

links-gui-included-2 = Incluído

links-gui-include = Incluir

links-gui-captured-file-name = Nome do arquivo na captura

links-gui-file-name = Nome do arquivo

links-gui-captured-directory = Pasta da captura

links-gui-this-entry-s-directory = Pasta desta entrada

links-gui-discard-edit-and-reload = Descartar edição e recarregar

links-gui-reload-review = Recarregar revisão

links-gui-import-complete = { $files ->
        [one] Um arquivo importado. Confira o texto e escolha Revisar lote. Nenhum download foi iniciado.
       *[other] { $files } arquivos importados. Confira o texto e escolha Revisar lote. Nenhum download foi iniciado.
    }

links-gui-submission-summary = Novos aceites: { $accepted } · Iniciados: { $started } · Já aceitos: { $existing } · A corrigir: { $rejected }

links-gui-no-own-cap-aggregate = Sem limite próprio. Os limites agregados continuam válidos

links-gui-policy-summary = { $mode } · até { $streams } fluxos · { $rate }

links-gui-retired-receipt = Registro retirado · { $id } · r{ $previous } → r{ $revision } · recibo { $sequence }

links-gui-job-details = Registro do trabalho r{ $revision } · { $state } · { $policy } · { $destination }

links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }

links-gui-with-sources = { $summary } · { $sources }

links-gui-batch-placement = Opções das entradas pendentes · { $queue } · Revisão das entradas pendentes r{ $revision } · { $priority } · { $origin } · { $policy } · Pasta: { $directory }

links-gui-retired-provenance = { $receipt } · A captura do link e do destino foi preservada. Não é possível verificar a fila e a política aplicadas anteriormente.

links-gui-unobserved-provenance = UUID { $id } · A captura do link e do destino foi preservada. Sem o registro atual, não é possível verificar a fila e a política aplicadas. Inspecione o UUID ou recarregue.

links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · Política: { $policy } · Destino: { $directory }

links-gui-reconfigure-title = Reconfigurar lote «{ $name }» r{ $revision }

links-gui-configure-scope = Aplica-se a { $pending } entradas pendentes, selecionadas ou não. As { $accepted } entradas aceitas mantêm seus trabalhos e opções.

links-gui-new-directory-value = Nova pasta: { $directory }

links-gui-apply-pending = Aplicar a { $pending } entradas pendentes

links-gui-inherited-directory-value = Pasta herdada da fila: { $directory }

links-gui-batch-counts = { $entries } entradas · { $accepted } aceitas

links-gui-reopen-name = Reabrir lote { $name }

links-gui-state-size = { $state } · { $size }

links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }

links-gui-toggle-row = Alternar inclusão da linha { $id }

links-gui-source-destination = { $source } · { $destination }

links-gui-entry-heading = Entrada { $id }

links-gui-captured-origin-value = Origem capturada: { $origin }

links-gui-origin-value = Origem: { $origin }

links-gui-selected-count = { $selected } de { $total } selecionadas · Espaço total desconhecido

links-gui-remove-title = Remover lote «{ $name }»

links-gui-remove-consequence = Serão preservados { $accepted } trabalhos aceitos. Apenas o registro do lote será removido. Os trabalhos e arquivos serão mantidos.

links-gui-observation-unavailable = Não há leitura atual de Links. A captura local foi preservada. Aguarde uma leitura válida do daemon antes de revisar ou aplicar alterações.

links-gui-observation-last-known = Exibindo os últimos lotes e filas conhecidos. A captura e as edições foram preservadas. Aguarde uma leitura atual do daemon antes de aplicar alterações.

links-tui-the-capture-changed-loaded-text-was-not = A captura mudou. O texto carregado não foi aplicado. Importe novamente.

links-tui-tab-action-arrows-space-change-enter-apply = Tab: ação | Setas/Espaço: alterar
    Enter: aplicar | Esc: voltar

links-tui-reading-esc-cancel-d-downloads-ctrl-c = Lendo. Esc: cancelar | d: Downloads
    Ctrl+C: sair

links-tui-waiting-esc-downloads-ctrl-c-quit = Aguardando. Esc: Downloads | Ctrl+C: sair

links-tui-f2-esc-back-up-down-scroll = F2/Esc: voltar | ↑/↓: rolar

links-tui-up-down-pageup-pagedown-scroll-j-job = ↑/↓/PageUp/PageDown: rolar
    j: trabalho | Esc/Enter: voltar

links-tui-g-confirm-pending-options-esc-enter-back = g: confirmar opções pendentes
    Esc/Enter: voltar sem aplicar

links-tui-n-new-f-import-enter-open-d = n: novo | f: importar | Enter: abrir
    d: Downloads

links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Enter: campo | Ctrl+G: fila
    Ctrl+O: política | F2: origens | Esc: lotes

links-tui-tab-action-enter-line-button-esc-back = Tab: ação | Enter: linha/botão
    Esc: voltar | Ctrl+U: limpar caminhos

links-tui-space-mark-all-none-e-edit-v = Espaço: marcar | */-: todos/nenhum | e: editar | v: opções
    Ctrl+G: fila | Ctrl+O: política | f: importar
    h: salvar | i: iniciar | j: trabalho | x: remover | H: Biblioteca

links-tui-tab-field-enter-apply-blank-url-keeps = Tab: campo | Enter: aplicar | URL vazia: manter | Esc: voltar

links-tui-h-confirm-save-esc-back = h: confirmar e salvar | Esc: voltar

links-tui-i-confirm-start-esc-back = i: confirmar início | Esc: voltar

links-tui-x-confirm-remove-batch-only-esc-back = x: confirmar remoção só do lote | Esc: voltar

links-tui-capture-values-and-sources = Valores e origens da captura

links-tui-last-preview-draft-changed = Última prévia. O rascunho mudou

links-tui-no-daemon-values-ctrl-g-previews = Sem valores do daemon. Ctrl+G: visualizar.

links-tui-0-no-job-cap-global-host-caps = 0 remove o limite do trabalho. Os limites globais, do host e da fila continuam válidos.

links-tui-all-pending-including-edited-paths-names-kept = TODAS as entradas pendentes, inclusive caminhos editados.
    Nomes preservados. Entradas aceitas mantidas.
    A pasta das pendentes será substituída pela da fila.

links-tui-options-of-all-pending-entries-only-each = Opções apenas das entradas pendentes, em TODAS elas.
    Cada destino e sua origem serão mantidos.
    Entradas e trabalhos aceitos serão preservados.

links-tui-applied-queue = Fila aplicada

links-tui-priority = Prioridade

links-tui-policy = Política

links-tui-directory = Pasta

links-tui-captured-destination = Destino capturado

links-tui-captured-origin = Origem capturada

links-tui-previous-applied-options-are-not-verifiable-from = A captura não permite verificar as opções aplicadas anteriormente. A configuração atual do lote descreve apenas as entradas pendentes.

links-tui-retired-acceptance = Aceite retirado

links-tui-original-capture-data-not-current-job-options = Dados da captura original. As opções atuais do trabalho podem ser diferentes. Esta entrada continua aceita e não cria um novo download.

links-tui-accepted-actual-job-options-j-opens-effective = Aceito: opções reais do trabalho. j abre a política efetiva do trabalho.

links-tui-refresh-batch-or-press-j-to-inspect = Atualize o lote ou pressione j para inspecionar o mesmo UUID. A entrada permanece aceita.

links-tui-links-one-per-line-64kib = Links: um por linha, até 64 KiB

links-tui-inherited-directory-field-unused = Pasta herdada (campo sem uso)

links-tui-package-batch = Lote

links-tui-create-review-no-transfer = [ Criar revisão sem transferir ]

links-tui-import-files = [ Importar arquivos… ]

links-tui-utf-8-files-up-to8-one-per = Listas de links, Metalink 4

links-tui-reading-files-capture-is-kept = Lendo arquivos. A captura foi preservada

links-tui-esc-cancel-read = [ Esc: cancelar leitura ]

links-tui-d-downloads-read-in-background = d: Downloads. Leitura em segundo plano

links-tui-no-batches-n-new-or-paste-links = Nenhum lote. Use n para criar ou cole links.
    Revise antes de iniciar.

links-tui-batch = Lote

links-tui-selected = Selecionado

links-tui-full-destination-name = Destino e nome completos

links-tui-new-url-blank-keeps = Nova URL (deixe em branco para manter)

links-tui-stored-url-stays-private-change-destination-to = A URL salva permanece privada.
    Altere o destino para manter os dois.

links-tui-apply-revision = [ Aplicar revisão ]

links-tui-remove-batch-only = Remover apenas o lote

links-tui-save-selected = Salvar selecionados

links-tui-start-selected = Iniciar selecionados

links-tui-jobs-and-files-are-preserved = Trabalhos e arquivos são preservados.

links-tui-duplicates-are-literal-evidence-not-identity-go = As duplicatas indicam valores de texto iguais. O conteúdo pode ser diferente. Volte para manter ambos com destinos distintos. As rejeições são informadas por linha. Tamanho desconhecido.

links-tui-size-unknown = Tamanho desconhecido

links-tui-retired = Retirado

links-tui-error = Erro

links-tui-reload = Recarregar

links-tui-warning = Aviso

links-tui-ready = Pronto

links-tui-retired-acceptance-original-capture = Aceite retirado. Captura original

links-tui-policy-prepared = Política preparada localmente. Ctrl+G revisa a fila e o escopo.

links-tui-pending-capture = Aguarde a confirmação pendente de Links. A captura foi preservada.

links-tui-invalid-paste = Texto colado inválido ou acima de 64 KiB. A captura foi preservada. Divida a lista ou remova caracteres de controle.

links-tui-invalid-input = Entrada inválida ou muito longa. Corrija o campo. O rascunho foi preservado.

links-tui-no-pending-config = Nenhuma entrada pendente para configurar. Os trabalhos aceitos mantêm suas opções.

links-tui-no-pending-options = Nenhuma entrada pendente. j abre as opções de cada trabalho.

links-tui-recipe-preview = Ctrl+G: confira e aceite o perfil de transferência antes de criar o lote.

links-tui-incomplete-response = Resposta incompleta do lote. Mantenha o rascunho e inspecione a mesma solicitação antes de tentar de novo.

links-tui-batch-removed = Lote removido. Trabalhos e arquivos preservados.

links-tui-retry-notice = Repita a mesma ação se necessário. A chave e a revisão foram preservadas.

links-tui-read-cancelled = Leitura cancelada. A captura foi preservada.

links-tui-technical-error = Não foi possível preparar o destino. Confira o caminho. O rascunho foi preservado. Detalhe técnico (pode estar abreviado): { $detail }

links-tui-imported-count = { $files ->
    [one] { $files } arquivo carregado. Revise antes de criar. Nenhum download foi iniciado.
   *[other] { $files } arquivos carregados. Revise antes de criar. Nenhum download foi iniciado.
    }

links-tui-submission-counts = Aceitos: { $accepted } · Iniciados: { $started } · Rejeitados: { $rejected }

links-tui-field-value = { $label }: { $value }

links-tui-policy-values = { $mode } / { $streams } / { $rate }

links-tui-global-stamp = Referência global r{ $revision }

links-tui-queue-stamp = Fila { $id } r{ $revision }

links-tui-identity = { $name }
    { $id }
    r{ $revision }

links-tui-queue-pending = { $name } r{ $revision } | { $pending } pendentes

links-tui-entry-identity = Lote { $id } r{ $revision } / entrada { $entry }

links-tui-job-id = Trabalho: { $id }

links-tui-retired-record = { $label }: { $id } r{ $revision }

links-tui-queue-policy-snapshot = Estado da fila r{ $revision }: { $policy }

links-tui-queue-creation = Fila na criação: { $name } r{ $revision }

links-tui-append-capture = [ Acrescentar à captura ]

links-tui-replace-capture = [ Substituir captura ]

links-tui-back-without-reading = [ Voltar sem ler ]

links-tui-jobs = Trabalhos

links-tui-selection-count = { $selected }/{ $entries }

links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | { $rows } selecionadas
    { $warnings } avisos
    { $description }

links-tui-review-heading = { $name } | r{ $revision } | { $size }

links-tui-row-name = { $entry } { $name }

links-tui-submission-result = { $status }: { $problem }

links-tui-public-diagnostic-message = Mensagem pública de diagnóstico:

links-tui-public-diagnostic-action = Ação pública de diagnóstico:

links-tui-public-diagnostic-abbreviated = O diagnóstico público já está abreviado. O registro privado foi preservado.

links-package-title = Pacotes

links-package-none = Sem pacote

links-package-legacy = Pacote não registrado no aceite

links-package-create = Criar pacote

links-package-rename = Renomear pacote

links-package-assign = Atribuir linhas

links-package-remove = Remover pacote vazio

links-package-unconfirmed = Esta edição não foi confirmada. Inspecione o lote e os pacotes antes de decidir como prosseguir. A edição não será reenviada.

links-package-scope = { $action } · Lote { $batch }, revisão { $revision } · Linhas: { $rows }

links-package-label = { $name } (ID { $id })

links-package-row-accepted = Linha { $row } · Aceito: { $label }

links-package-row-pending = Linha { $row } · Pendente: { $label }

links-package-heading = Pacotes do lote { $batch } · Revisão { $revision }

links-package-no-origin = Trabalho { $id }: lote de origem não registrado.

links-package-origin = Trabalho { $id } · Aceito a partir do lote { $batch }, linha { $row } · { $label }

links-package-invalid-name = [{ $code }] Informe um nome de 1 a 128 bytes em UTF-8, sem caracteres de controle nem espaços nas extremidades.

links-package-capacity = [{ $code }] Este lote já tem 16 pacotes. Remova um pacote sem uso antes de criar outro.

links-package-not-found = [{ $code }] O pacote não existe neste lote. Confira os IDs de pacote atuais.

links-package-invalid-rows = [{ $code }] Informe de 1 a 128 IDs distintos de linhas pendentes deste lote.

links-package-entry-accepted = [{ $code }] Linhas já aceitas mantêm o pacote original. Retire a linha desta edição.

links-package-not-empty = [{ $code }] Mova as linhas pendentes para fora deste pacote antes de removê-lo.

links-package-group = { $label } · Selecionadas: { $selected } · Pendentes: { $pending } · Aceitas: { $accepted }

links-package-space = { $unknown ->
    [0] Linhas pendentes selecionadas · Total em bytes: { $bytes } · Tamanhos desconhecidos: 0.
   *[other] Linhas pendentes selecionadas · Subtotal conhecido em bytes: { $bytes } · Tamanhos desconhecidos: { $unknown } · Total desconhecido.
    }

links-package-all-selected = Selecionadas em todos os pacotes: { $count }. O agrupamento mantém a ordem de envio.

links-package-tui-open = P: pacotes

links-package-tui-keys = ←/→: grupo · ↑/↓: linha · Espaço: marcar · N: criar · R: renomear · A: atribuir · D: remover · F5: atualizar · Esc: voltar

links-package-tui-name-keys = Enter: revisar · Esc: voltar

links-package-tui-confirm-keys = Y: aplicar · PgUp/PgDn: rolar · Esc: voltar. Após conflito ou edição não confirmada, F5 atualiza e Enter revisa a nova versão.

links-package-tui-origin = F8 Origem

links-package-tui-origin-keys = F5: atualizar · ↑/↓: rolar · Esc: voltar

links-package-cli-help = Inspecionar ou editar os pacotes de um lote. As edições exigem a revisão observada do lote.

links-package-cli-list = Listar os pacotes e as linhas na revisão exata solicitada do lote.

links-package-cli-origin = Inspecionar o lote de origem registrado para um trabalho.

links-package-cli-name = Nome do pacote: de 1 a 128 bytes em UTF-8, sem espaços nas extremidades.

links-package-cli-rows = IDs explícitos das linhas pendentes, separados por vírgulas ou espaços.

links-package-cli-revision = Use a revisão observada do lote. Em caso de conflito, revise novamente.

links-package-cli-none = Remover a atribuição de pacote apenas das linhas listadas.

links-package-cli-package = ID positivo de um pacote deste lote.

links-package-cli-reread = As leituras de pacotes e do lote não correspondem mais à mesma revisão. Inspecione o lote novamente.

links-package-refresh = Atualizar pacotes

links-package-back = Voltar

links-package-confirm = Confirmar edição

links-package-name = Nome do pacote

links-package-mark-row = Marcar ou desmarcar linha

links-package-inspect-origin = Inspecionar lote de origem

links-package-pending = Aguardando confirmação…

links-package-review = Revisar edição do pacote

links-package-detail-stale = O lote mudou. Atualize os pacotes e revise o rascunho antes de aplicar.

links-package-marks = Linhas marcadas: { $rows }

links-package-prev = Grupo anterior

links-package-next = Próximo grupo

links-gui-drop-occupied = Conclua ou feche o editor atual ou a operação pendente e solte os links novamente. Sua posição e a captura foram preservadas.

links-gui-drop-line = O link solto na linha { $line } não é uma URL HTTP(S) válida sem credenciais ou excede 8192 bytes. Nada foi adicionado.

links-gui-drop-invalid = Solte um ou mais links HTTP(S) sem credenciais. Nada foi adicionado.

links-gui-drop-read-failed = Liquid não conseguiu ler os dados soltos. O rascunho foi preservado. Solte os links novamente ou copie e cole em Links.

links-gui-drop-limit = A captura excederia 128 links ou 64 KiB. Reduza a lista e solte-a de novo. Nada foi adicionado.

links-gui-drop-controls = A captura atual contém caracteres de controle. Edite-a antes de soltar links. Nada foi adicionado.

links-gui-drop-prepared = Os links soltos foram acrescentados à captura. Revise a lista antes de salvar um lote.

links-gui-drop-dismiss = Fechar aviso

clipboard-title = Área de transferência

clipboard-watch = Monitorar links copiados (F9)

clipboard-suspend = Área de transferência ativa · Parar (F9)

clipboard-https = Somente HTTPS

clipboard-review = Adicionar link copiado ao rascunho

clipboard-added = Link copiado adicionado ao rascunho. Revise antes de salvar.

clipboard-unavailable = O monitoramento está indisponível nesta sessão. Cole os links no rascunho.

clipboard-starting = Conectando à área de transferência…

clipboard-finish-editor = Conclua a edição ou a operação atual e adicione o link copiado ao rascunho.

clipboard-tui-paste = F8 Colar
clipboard-tui-append = F8 Incluir
clipboard-tui-appended = Texto incluído. Revise antes de salvar.
clipboard-tui-ssh = Área de transferência inativa via SSH.
clipboard-tui-reading = Lendo a área de transferência…
clipboard-tui-paste-failed = Falha ao colar. Confira o texto copiado.
clipboard-tui-start = F9: monitorar links copiados

clipboard-tui-unavailable = Colar manualmente · F9: tentar monitorar de novo

clipboard-tui-starting = Conectando à área de transferência · F9: parar

clipboard-tui-active = Área de transferência ativa · F9: parar

clipboard-tui-https = HTTPS, sem ? ou # · Ctrl+T: filtrar

clipboard-tui-http = HTTP/HTTPS, sem ? ou # · Ctrl+T: filtrar

clipboard-tui-review = Ctrl+Y: adicionar link copiado ao rascunho

clipboard-rule = Links HTTP(S) sem credenciais, consulta ou fragmento.

clipboard-stopping = Interrompendo o monitoramento da área de transferência…

clipboard-failed = Não foi possível monitorar a área de transferência. Confira as permissões desta sessão, tente novamente ou cole manualmente.

clipboard-tui-failed = Erro na área de transferência · F9: tentar de novo ou colar manualmente

clipboard-tui-permission = Verifique a permissão ou cole · F9: tentar novamente

clipboard-permission = Permita que Liquid leia a área de transferência nos ajustes do sistema ou cole os links manualmente.

links-metalink-invalid = Cada arquivo de um documento Metalink 4 exige um nome simples, um SHA-256 do arquivo inteiro e de uma a cinco URLs HTTP(S). ({ $code })

links-metalink-separate = Importe cada documento XML separadamente em uma captura vazia.

links-metalink-reference = SHA-256 do Metalink: { $hash } · URLs alternativas: { $count }

links-xml-invalid = Use um único documento Metalink 4 em UTF-8 sem DTD. O limite é de 64 KiB e 4.096 nós XML. ({ $code })
