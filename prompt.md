Atue como um Engenheiro de Software Sênior especializado em desenvolvimento Windows, redes P2P/WebRTC e sistemas de baixa latência.

Preciso criar um aplicativo de acesso remoto leve, portátil e fácil de instalar para Windows, semelhante ao AnyDesk ou RustDesk, voltado para suporte técnico remoto a clientes.

1. Requisitos Principais do Produto
Leveza e Portabilidade: Deve gerar um executável único (.exe) leve (idealmente abaixo de 15–20 MB) que possa rodar diretamente sem instalação obrigatória (modo portátil) ou ser instalado com 1 clique como serviço do Windows.

Foco no Cliente (Sem fricção): Ao abrir o programa no computador do cliente, ele deve exibir imediatamente um ID único e uma Senha temporária (ou botão de "Aceitar Conexão") em uma interface limpa e intuitiva, sem exigir cadastro ou configurações de rede/roteador (NAT traversal).

Modo Técnico (Operador): Campo para digitar o ID do cliente, salvar clientes frequentes em uma lista simples e iniciar a sessão remota.

2. Funcionalidades Técnicas Essenciais
Captura de Tela de Baixa Latência: Captura rápida da tela do Windows (usando Desktop Duplication API / DXGI) com ajuste dinâmico de qualidade/FPS conforme a banda disponível.

Controle Remoto: Envio em tempo real de eventos de mouse (movimento, cliques, scroll) e teclado (incluindo atalhos do Windows e teclas especiais).

Transferência de Arquivos: Envio simples de arquivos do técnico para o cliente (arrastar e soltar ou seletor de arquivos) para instalar ferramentas ou drivers.

Área de Transferência (Clipboard): Sincronização básica de texto copiado entre técnico e cliente.

Segurança: Criptografia ponta a ponta na transmissão (TLS/DTLS) e autorização explícita do cliente antes de liberar o controle.

Acesso com Privilégios (UAC): Suporte para visualizar e clicar em janelas de administrador (Controle de Conta de Usuário do Windows) quando rodar instalado como serviço.

3. Arquitetura e Stack Tecnológica Sugerida
Proponha e implemente a melhor arquitetura dividida em duas partes:

Servidor de Sinalização / Relay (Backend leve): Um servidor simples (ex: Node.js, Go ou Rust) para pareamento via WebSockets e fallback TURN/Relay caso a conexão direta P2P (WebRTC / UDP hole punching) falhe atrás de firewalls ou CGNAT.

Cliente Desktop Windows (Frontend + Core): Escolha a stack mais leve e eficiente para Windows (ex: Rust + Tauri/egui, C++, ou C#/.NET 8 Native AOT) — justifique a escolha visando menor tamanho de binário, baixo consumo de RAM e facilidade de compilação.

4. O que você deve entregar agora
Arquitetura completa explicando o fluxo de conexão (geração de ID, sinalização, P2P/Relay, captura de tela e injeção de input).

Estrutura de pastas do projeto (Servidor + Cliente Windows).

Código funcional inicial (MVP):

Código completo do servidor de sinalização/relay.

Código completo do cliente Windows com interface gráfica mínima (exibindo ID/Senha e campo para conectar), captura de tela, transmissão e controle de mouse/teclado.

Instruções passo a passo de como compilar o .exe no Windows e rodar o servidor de sinalização gratuitamente ou em VPS simples.