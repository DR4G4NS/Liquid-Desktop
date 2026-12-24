## Files. Missing translations use the English catalog.

tools-files-list = Transferências de arquivos

tools-files-start = Baixar um arquivo por FTP, FTPS ou SFTP

tools-files-status = Inspecionar tarefa

tools-files-pause = Pausar e gravar em disco os dados pendentes do arquivo parcial

tools-files-resume = Retomar do ponto de recuperação confirmado

tools-files-restart = Recomeçar o arquivo parcial do zero

tools-files-retire = Remover o registro e manter os arquivos

tools-files-capabilities = Verificar protocolos disponíveis

tools-files-username = Nome de usuário no servidor (deixe em branco para FTP anônimo)

tools-files-pin = Impressão digital SHA-256 da chave do servidor SSH

tools-files-key = Chave privada SSH local (opcional)

tools-files-ca = Autoridade certificadora confiável para FTPS (opcional)

tools-files-tls = Modo FTPS (implicit ou explicit)

tools-files-max = Número máximo de bytes para este arquivo

tools-files-job = { $id } · { $protocol } · { $state } · { $bytes } bytes confirmados

tools-files-queued = Na fila

tools-files-running = Em transferência

tools-files-paused = Pausado

tools-files-interrupted = Interrompido

tools-files-failed = Requer atenção

tools-files-ready = Aguardando publicação

tools-files-completed = Concluído

tools-files-empty = Este perfil não tem transferências de arquivos.

tools-files-platform-available = Publicação segura disponível

tools-files-platform-pending = A publicação ainda precisa ser validada nesta plataforma.

tools-files-verified = SHA-256 conferido com o valor de referência

tools-files-calculated = SHA-256 calculado localmente

tools-files-retired = Registro removido

tools-files-partial = Arquivo parcial mantido em disco

tools-files-fix-input = Verifique o protocolo, o caminho absoluto, o modo TLS e os campos de autorização.

tools-files-fix-host-pin-required = Informe a impressão digital SHA-256 da chave do host fornecida pelo administrador do servidor SSH.

tools-files-fix-login-required = Informe o nome de usuário e uma conta autorizada ou uma chave privada local.

tools-files-fix-cleartext-credentials = Use FTPS ou SFTP para enviar uma senha fora da interface de loopback.

tools-files-fix-explicit-port = Especifique a porta de AUTH TLS na URL ftps://. Normalmente é a porta 21.

tools-files-fix-backend-unavailable = Verifique a versão do curl do sistema e a lista de protocolos disponíveis.

tools-files-fix-platform = A publicação por identificador de arquivo aberto ainda precisa ser validada nesta plataforma.

tools-files-fix-peer-identity = Confirme por um canal independente a autoridade certificadora, o nome TLS ou a impressão digital da chave do host SSH.

tools-files-fix-tls = Verifique a porta FTPS, o modo implicit ou explicit e a cadeia de certificados.

tools-files-fix-authentication = Verifique o nome de usuário, a conta ou a chave privada antes de tentar novamente.

tools-files-fix-not-found = Verifique o caminho do arquivo remoto e as permissões do usuário remoto.

tools-files-fix-resume-unsupported = O servidor rejeitou a posição de retomada. Confira o arquivo parcial e recomece do zero.

tools-files-fix-identity-changed = O arquivo parcial ou a origem mudou. Confira a soma de verificação antes de recomeçar.

tools-files-fix-restart-required = Confira o arquivo parcial e recomece do zero para obter o arquivo completo.

tools-files-fix-sha256-mismatch = O arquivo recebido difere da referência SHA-256. Verifique a origem e o hash antes de recomeçar.

tools-files-fix-output-exists = Mantenha ou mova o arquivo existente. Ao retomar, a publicação será tentada novamente sem transferir os dados outra vez.

tools-files-fix-publication-ready = Retome para publicar o arquivo já preparado em disco.

tools-files-fix-limit = Verifique a cota em bytes e o número de sessões e tarefas neste perfil.

tools-files-fix-storage = Verifique o espaço livre, as permissões e a integridade do diário do perfil.

tools-files-fix-profile-version = Atualize o Liquid para abrir esta versão do diário do perfil.

tools-files-fix-rate-changed = O limite de velocidade mudou. Retome com o novo limite ou recomece se a tarefa não tiver uma soma de verificação de referência.

tools-files-fix-id-conflict = Use um novo ID de solicitação para um conjunto diferente de parâmetros.

tools-files-fix-active = Pause esta sessão antes de remover o registro da tarefa.

tools-files-fix-job-missing = Verifique a lista de transferências de arquivos neste perfil.

tools-files-fix-paused = Confira o ponto de recuperação da tarefa e retome quando estiver pronto.

tools-files-fix-transport = Verifique a conexão e o servidor antes de retomar do ponto de recuperação.
