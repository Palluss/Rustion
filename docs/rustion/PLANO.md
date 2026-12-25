# Rustion 0.1.0 Preview • Kubuntu x86-64
Entregar um inicializador nativo em Rust para o Thorium M159 com perfil próprio e ícone configurável no KDE. Preservar sandbox e perfil do usuário. Medir a partida antes de atribuir ganhos ao navegador.

1. Validar os motores AVX2 e AVX-512 e a base de testes. Separar versão, perfil e identidade.
2. Migrar para Rust a lógica de personalização, inicialização, detecção de suporte e persistência. Evitar processos extras na partida.
3. Testar cores inválidas, cancelamento, reinstalação, caminhos com espaços, perfil isolado, ausência do motor, gravações simultâneas e desktop inválido.
4. Gerar pacote Debian com dependência do Thorium M159 oficial. Testar em instalação isolada, publicar código, pacote, instruções e SHA-256 no GitHub.

A distribuição inicial mantém Blink e V8 do Thorium. Windows e validação em hardware AVX-512 ficam em trilhas separadas.
