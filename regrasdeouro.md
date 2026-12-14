Modularidade Estrita: Nunca misture código de interface gráfica (ui/) com chamadas diretas da API do Windows (capture/, input/) ou lógica de rede (network/). Use interfaces ou canais de mensagens.

Sem Dependências Pesadas: Não adicione frameworks pesados, bibliotecas de UI baseadas em Chromium/Electron ou pacotes desnecessários que aumentem o tamanho final do .exe.

Resiliência de Rede: Toda conexão WebSocket ou P2P deve tratar desconexões abruptas, reconexão automática e limpeza de memória/handles do Windows ao encerrar a sessão.

Performance na Captura de Tela: Sempre envie apenas frames alterados ou utilize compressão eficiente (H.264/VP8/WebP/JPEG dinâmico) ajustando qualidade conforme a latência.

Segurança por Padrão:

Senhas de sessão devem ser geradas aleatoriamente a cada inicialização (mínimo 6 caracteres alfanuméricos).

Nunca permita controle remoto sem consentimento explícito ou senha válida.

Código Autoexplicativo e Tipado: Use tipagem forte, trate todos os erros explicitamente (sem unwrap() ou catch vazios em caminhos críticos) e documente funções que interagem com APIs nativas do Windows (Win32 API, DXGI).