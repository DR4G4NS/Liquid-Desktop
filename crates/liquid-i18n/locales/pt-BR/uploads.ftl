## Uploads. Missing translations use the English catalog.

tools-uploads-op-destinations = Destinos

tools-uploads-op-add-destination = Configurar destino

tools-uploads-op-remove-destination = Remover destino

tools-uploads-op-start = Enviar arquivo local

tools-uploads-op-jobs = Etapas de upload

tools-uploads-op-status = Inspecionar upload

tools-uploads-op-pause = Pausar upload

tools-uploads-op-resume = Retomar upload

tools-uploads-op-abort = Cancelar e limpar os dados temporários remotos

tools-uploads-op-confirm-remote = Verificar e aceitar o resultado incerto de MOVE

tools-uploads-op-retire = Remover o registro e manter os arquivos

tools-uploads-op-publish-link = Criar uma cópia compartilhada temporária

tools-uploads-op-links = Links compartilhados

tools-uploads-op-reveal-link = Revelar o link de acesso para quem o possuir

tools-uploads-op-revoke-link = Revogar o link e remover sua cópia

tools-uploads-field-request-id = ID da solicitação (opcional)

tools-uploads-field-label = Nome do destino

tools-uploads-field-backend = Protocolo de armazenamento

tools-uploads-field-base = URL de um bucket S3 ou de uma coleção WebDAV existente

tools-uploads-field-account = UUID da conta autorizada nessa origem

tools-uploads-field-username = Nome de usuário WebDAV ou ID da chave de acesso S3

tools-uploads-field-region = Região S3 (apenas S3)

tools-uploads-field-allow-links = Permitir links S3 revogáveis

tools-uploads-field-source = Arquivo local

tools-uploads-field-key = Chave relativa do objeto

tools-uploads-field-sha256 = SHA-256 esperado (opcional)

tools-uploads-field-id = Identificador

tools-uploads-field-destination = ID do destino

tools-uploads-field-expires-seconds = Validade em segundos (60–86400)

tools-uploads-no-items = Nenhum registro

tools-uploads-total = Bytes de origem

tools-uploads-checkpoint = Bytes disponíveis para retomada

tools-uploads-verified = SHA-256 remoto confirmado pela releitura do objeto

tools-uploads-original-kept = Arquivo local preservado

tools-uploads-state = Estado

tools-uploads-expiry = Expiração (segundos Unix em UTC)

tools-uploads-copy-url = URL de acesso privado

tools-uploads-upload = Upload

tools-uploads-queued = Na fila

tools-uploads-running = Em execução

tools-uploads-paused = Pausado

tools-uploads-interrupted = Interrompido

tools-uploads-failed = Falhou

tools-uploads-abort-pending = Limpeza pendente

tools-uploads-cancelled = Cancelado

tools-uploads-complete = Concluído

tools-uploads-active = Ativo

tools-uploads-revoking = Revogação em andamento

tools-uploads-revoked = Revogado

tools-uploads-preparing = Em preparação

tools-uploads-expired = Expirado

tools-uploads-recovery-ambiguous = Confira a chave remota. Se a resposta de MOVE do WebDAV foi perdida, confirme o resultado relendo o objeto publicado. Revise os uploads S3 incompletos se o ID deles foi perdido.

tools-uploads-recovery-auth = Autorize a conta para esta origem e verifique as permissões de leitura e escrita.

tools-uploads-recovery-busy = Confira a etapa e retome quando houver recursos disponíveis.

tools-uploads-recovery-changed = A origem mudou ou a releitura do objeto remoto retornou dados diferentes. Confira as duas cópias e o SHA-256 esperado.

tools-uploads-recovery-cleanup = Confira o objeto temporário ou a sessão multipart no backend. Depois de removê-lo no servidor, cancele novamente para verificar a limpeza.

tools-uploads-recovery-conflict = Confira o objeto existente e as etapas vinculadas. Use outra chave para manter os dois arquivos.

tools-uploads-recovery-config = Verifique o endpoint, a conta, a chave relativa do objeto, a região e a referência SHA-256.

tools-uploads-recovery-limit = Escolha um arquivo de origem de até 2 GiB ou remova registros concluídos antes de continuar.

tools-uploads-recovery-links = Links revogáveis exigem um upload verificado e um destino S3 privado com essa opção ativada e permissões para copiar, ler e excluir.

tools-uploads-recovery-expiry = O link está inativo ou expirou. Crie outro link para conceder novo acesso.

tools-uploads-recovery-local = Verifique se o caminho absoluto de origem aponta para um arquivo regular com permissão de leitura.

tools-uploads-recovery-missing = Atualize os destinos, as etapas e os links do perfil.

tools-uploads-recovery-network = Confira o servidor e retome a mesma etapa a partir do último comprovante salvo em disco.

tools-uploads-recovery-quota = O destino recusou o tamanho, a cota ou a frequência das solicitações. Libere espaço ou aguarde antes de retomar.

tools-uploads-recovery-storage = Preserve o perfil e verifique o espaço local disponível, as permissões e a versão do banco de dados.

tools-uploads-recovery-redirect = Use a URL final do backend e autorize essa origem antes de retomar.
