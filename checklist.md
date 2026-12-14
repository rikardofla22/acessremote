Checklist de Desenvolvimento (Para não se perder)

Siga estas fases na ordem. Não passe para a próxima etapa sem testar a anterior.

#### Fase 1: Fundação e Conexão (O "Coração")
- [ ] **Definir a Stack:** Escolher a linguagem do Cliente Windows (ex: Rust ou C# AOT) e do Servidor (ex: Node.js ou Go).
- [ ] **Criar o Servidor de Sinalização:** Implementar servidor WebSocket que recebe conexões, registra um ID único de 9 dígitos e encaminha mensagens entre Técnico e Cliente.
- [ ] **Testar Pareamento:** Abrir duas instâncias locais do cliente; uma gera o ID/Senha, a outra digita o ID/Senha e ambas exibem *"Conectado com sucesso"* no console.

#### Fase 2: Vídeo e Controle Básico (O MVP Funcional)
- [ ] **Captura de Tela (Cliente):** Capturar a tela principal do Windows e comprimir os quadros (frames).
- [ ] **Transmissão de Vídeo:** Enviar os frames via WebRTC DataChannel / MediaStream (ou WebSocket binário inicialmente para validar) até a tela do Técnico.
- [ ] **Visualizador (Técnico):** Criar a janela onde o Técnico enxerga a tela do cliente em tempo real.
- [ ] **Controle de Mouse:** Capturar posição `(X, Y)` proporcional à resolução da tela e cliques na janela do Técnico e replicar no Windows do Cliente usando `SendInput`.
- [ ] **Controle de Teclado:** Capturar teclas digitadas (incluindo `Enter`, `Backspace`, `Ctrl`, `Alt`, `Tab`, `Win`) e replicar no Cliente.

#### Fase 3: Experiência de Uso e Ferramentas de Suporte
- [ ] **Interface Limpa (UI):**
  - Tela inicial mostrando: **Seu ID**, **Sua Senha** (com botão copiar), e campo **Conectar a um parceiro**.
  - Barra de ferramentas na sessão remota: *Qualidade de vídeo*, *Ctrl+Alt+Del*, *Desconectar*.
- [ ] **Área de Transferência (Clipboard):** Sincronizar Ctrl+C / Ctrl+V de texto entre você e o cliente.
- [ ] **Transferência de Arquivos:** Adicionar botão ou arrastar-e-soltar para enviar instaladores/programas para a Área de Trabalho ou Downloads do cliente.
- [ ] **Lista de Clientes Salvos:** Salvar localmente (JSON/SQLite) o apelido e ID dos seus clientes frequentes.

#### Fase 4: Acabamento Profissional Windows
- [ ] **Suporte a Múltiplos Monitores:** Permitir alternar entre Monitor 1 e Monitor 2 caso o cliente use duas telas.
- [ ] **Modo Instalação como Serviço (UAC):** Criar opção *"Instalar neste computador"* para rodar como Serviço do Windows e permitir clicar em janelas de Administrador (UAC) e tela de bloqueio.
- [ ] **Empacotamento Final:** Compilar em modo *Release* gerando um único `.exe` leve, testar em uma máquina virtual (VM) limpa com Windows 10 e Windows 11.
- [ ] **Deploy do Servidor:** Subir o servidor de sinalização na nuvem (Render/Railway/VPS) e apontar o `.exe` para o endereço definitivo.

Se quiser, posso gerar o código inicial da **Fase 1** (Servidor + Cliente conectando por ID/Senha) na linguagem que você preferir começar.