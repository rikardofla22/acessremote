# AGENTS.md - Regras e Arquitetura do Projeto de Acesso Remoto

## 1. Visão Geral do Projeto
Aplicativo de acesso remoto leve, portátil e de baixa latência para Windows, focado em suporte técnico rápido a clientes (estilo AnyDesk/RustDesk).
- **Objetivo principal:** Binário Windows leve (< 20 MB), abertura instantânea sem instalação obrigatória, conexão via ID + Senha temporária e controle remoto fluido.

## 2. Estrutura de Diretórios Obrigatória
Mantenha uma separação estrita entre o servidor de sinalização, o núcleo nativo do Windows e a interface gráfica:

```text
/
├── AGENTS.md                 # Regras de arquitetura e padrões deste projeto
├── README.md                 # Instruções de build e execução
├── server/                   # Backend leve de sinalização (WebSockets + STUN/TURN config)
│   ├── src/
│   │   ├── index.*           # Ponto de entrada do servidor
│   │   ├── signaling.*       # Gerenciamento de salas, IDs e troca de SDP/ICE
│   │   └── auth.*            # Validação simples de tokens/senhas de sessão
│   └── package.json / Cargo.toml / go.mod
├── client-windows/           # Aplicação Desktop Windows
│   ├── src/
│   │   ├── main.*            # Ponto de entrada (decide entre modo GUI ou Serviço Windows)
│   │   ├── core/             # Lógica principal e máquina de estados da conexão
│   │   ├── network/          # Cliente WebSocket (sinalização) e WebRTC/P2P (vídeo/dados)
│   │   ├── capture/          # Captura de tela Windows (DXGI Desktop Duplication / GDI fallback)
│   │   ├── input/            # Injeção de eventos de mouse e teclado (Win32 SendInput)
│   │   ├── transfer/         # Transferência de arquivos e sincronização de clipboard
│   │   ├── service/          # Instalação e comunicação IPC com Serviço Windows (suporte UAC)
│   │   └── ui/               # Interface gráfica minimalista (Tela Inicial, Sessão Remota)
│   └── assets/               # Ícones e recursos embutidos no executável

## 5. Compatibilidade Futura com Microsoft Store (MSIX)
- **Caminhos de Arquivos:** Nunca salve configurações, logs ou clientes salvos na mesma pasta do `.exe` (em pacotes MSIX a pasta de instalação é somente leitura). Sempre utilize `%LOCALAPPDATA%\NomeDoApp` ou `%APPDATA%\NomeDoApp`.
- **Conformidade de Transparência:** A interface deve sempre exibir claramente quando uma sessão remota está ativa e fornecer um botão imediato para o cliente encerrar a conexão.
- **Modo Dual (Portátil vs. Store):** O código deve funcionar plenamente como aplicativo de usuário padrão (sem exigir privilégios de Administrador para abrir), tratando a elevação/serviço Windows como um recurso opcional e desacoplado.