<p align="center"><img src="assets/icon.svg" width="112" alt="ScanLink"></p>

# ScanLink v0.1.0

**Transforma o telemóvel num leitor de códigos de barras sem fios para o computador.**

ScanLink é uma aplicação desenvolvida em Rust que disponibiliza um scanner através do navegador de um dispositivo ligado à mesma rede local. Os códigos lidos são enviados ao computador por WebSocket e introduzidos no campo que tiver o foco, simulando um teclado. Não exige uma aplicação mobile dedicada nem integração específica com o software de destino.

Esta é a versão 0.1.0 de distribuição, baseada no protótipo 0.3.1. A numeração foi reiniciada sem remover as funcionalidades existentes.

## Índice

- [Funcionalidades](#funcionalidades)
- [Requisitos](#requisitos)
- [Instalação no Windows](#instalação-no-windows)
- [Primeira ligação](#primeira-ligação)
- [Utilização diária](#utilização-diária)
- [Certificados e segurança](#certificados-e-segurança)
- [Compilação a partir do código-fonte](#compilação-a-partir-do-código-fonte)
- [Criar o instalador NSIS](#criar-o-instalador-nsis)
- [Dados e logs](#dados-e-logs)
- [Arquitectura](#arquitectura)
- [Resolução de problemas](#resolução-de-problemas)
- [Testes de aceitação](#testes-de-aceitação)
- [Limitações](#limitações)

## Funcionalidades

- Servidor local em Rust, com painel de administração no navegador.
- Leitura pela câmara através da API `BarcodeDetector`, quando suportada pelo navegador; introdução manual como alternativa.
- Comunicação WebSocket sobre TLS (WSS), sem serviço externo.
- Simulação de teclado com Enter opcional, activada explicitamente no painel.
- PIN de seis dígitos personalizável ou gerado aleatoriamente.
- Detecção dos IPv4 locais, prioridade à rota principal e selector de adaptadores.
- QR Code para abrir a configuração inicial do telemóvel.
- Geração automática de autoridade certificadora e certificados HTTPS por instalação, sem mkcert.
- Download do certificado público no scanner e na página de configuração HTTP.
- Bloqueio de leituras repetidas enquanto o código permanece detectado.
- Histórico em memória das últimas 100 introduções bem-sucedidas.
- Ícone na área de notificação do Windows, popup de inicialização, acesso às definições e aos logs, e opção de sair.
- Bloqueio de múltiplas instâncias por directório de dados.
- Logs persistentes e instalador NSIS incluído no código-fonte.

## Requisitos

### Computador de destino

Windows com arquitectura compatível com o executável compilado, sessão gráfica activa, acesso à rede local e permissão de escrita no directório de dados do utilizador. Não necessita de Rust, Cargo, Node.js, mkcert ou Internet durante a utilização normal. Dependendo do ambiente de compilação, poderá ser necessário o Microsoft Visual C++ Redistributable correspondente à arquitectura do executável.

O Linux dispõe de uma entrada de execução por terminal; a integração de bandeja é exclusiva do Windows nesta versão. A simulação de teclado em Linux depende do ambiente gráfico e das dependências do Enigo; Wayland não é garantido. macOS não foi validado.

### Telemóvel

- Android ou iOS, ligado a uma rede que consiga alcançar o computador.
- Navegador com acesso à câmara em contexto seguro e suporte à API `BarcodeDetector` para leitura contínua.
- Permissão para instalar e confiar na autoridade certificadora local.

A compatibilidade depende do navegador e do sistema, não apenas do modelo do dispositivo. Nem todos os navegadores disponibilizam `BarcodeDetector`; a entrada manual continua disponível. Não existe descodificador ZXing incorporado nesta versão.

## Instalação no Windows

1. Obtém o instalador `ScanLink-Setup-0.1.0.exe` criado conforme as instruções abaixo, ou o executável release correspondente.
2. Executa o instalador, escolhe a pasta e conclui a instalação. Por omissão, instala em `%LOCALAPPDATA%\Programs\ScanLink`, sem elevação administrativa.
3. Abre ScanLink pelo menu Iniciar. Se o Windows solicitar acesso à rede, permite apenas nas redes privadas de confiança.
4. Aguarda o popup de confirmação. O ícone pode ficar na área de ícones ocultos junto ao relógio.
5. Clica com o botão direito no ícone e escolhe **Definições**. O painel abre em `http://127.0.0.1:8765`.

Também podes executar directamente `scanlink.exe`, sem instalador. Não copies certificados de outro computador. A primeira execução cria os dados e certificados automaticamente.

O instalador não configura automaticamente a firewall, não instala certificados no telemóvel e não cria arranque automático com o Windows. O executável release não abre uma consola. Para terminar, usa **Sair do ScanLink** na bandeja.

## Primeira ligação

### 1. Escolher o endereço correcto

No painel, confirma o IP seleccionado. O primeiro endereço é recomendado pela aplicação com base na rota do sistema. Se houver VPN, WSL, Hyper-V ou vários adaptadores, escolhe o IPv4 da rede acessível pelo telemóvel. Em caso de dúvida, executa `ipconfig` no Windows e consulta o adaptador Wi-Fi ou Ethernet activo.

Exemplo (substitui pelo IP real):

| Serviço | Endereço | Acesso |
| --- | --- | --- |
| Definições | `http://127.0.0.1:8765` | Apenas no computador |
| Configuração inicial | `http://192.168.1.25:8080/` | Rede local |
| Scanner | `https://192.168.1.25:8443/` | Rede local |

O QR Code abre a página de configuração HTTP, não o scanner directamente. O endereço HTTPS do painel é clicável e pode ser copiado. O QR acompanha o IP seleccionado.

### 2. Instalar o certificado público

Digitaliza o QR Code com a câmara do telemóvel ou abre o endereço HTTP de configuração. Confirma que estás ligado ao computador correcto e a uma rede de confiança. Descarrega `ScanLink-CA.crt`.

Antes de instalar uma CA, confirma a sua origem por um canal independente. Podes comparar o SHA-256 do ficheiro descarregado com o ficheiro público `ca.pem` do computador (os bytes servidos são os mesmos). No Windows:

```cmd
certutil -hashfile "%LOCALAPPDATA%\ScanLink\certificates\ca.pem" SHA256
```

Não instales uma CA recebida de uma fonte desconhecida. A página HTTP não autentica o servidor nem cifra o tráfego; a verificação independente é especialmente importante.

**Android:** abre as Definições, procura Segurança, Credenciais ou Instalar certificado e selecciona Certificado de CA. Escolhe o ficheiro descarregado e confirma os avisos do sistema. Os nomes dos menus variam por fabricante e versão; pode ser necessário um bloqueio de ecrã.

**iOS:** se o sistema disponibilizar a instalação do certificado como perfil, abre Definições > Geral > VPN e gestão de dispositivos e instala o perfil. Em Geral > Informações > Definições de confiança de certificados, activa a confiança total para a CA ScanLink. A disponibilidade e os nomes dos menus variam; dispositivos geridos podem impedir esta operação.

Em alternativa, o scanner HTTPS tem uma secção **Configurar certificado / acesso à câmara**, antes do PIN. Se o navegador apresentar um aviso de certificado, prefere a página HTTP de configuração e verifica a origem da CA; não introduzas o PIN nem dados sensíveis numa ligação não verificada.

Fecha e reabre o navegador após instalar a CA. O aviso de certificado deverá desaparecer se o endereço, a validade e a confiança estiverem correctos.

### 3. Autenticar e testar

1. Abre o endereço HTTPS do scanner no telemóvel.
2. Introduz o PIN de seis dígitos mostrado no painel do computador.
3. No computador, activa **Saída de teclado**. O Enter está activo por omissão e pode ser desactivado.
4. Abre o Bloco de Notas e coloca o cursor no documento.
5. No telemóvel, usa primeiro o campo de teste manual e carrega em **Enviar**.
6. Confirma que o texto aparece no computador.
7. Carrega em **Activar câmara**, concede a permissão e aponta para um código de barras.

## Utilização diária

Abre o ScanLink, confirma o endereço e o PIN no painel e liga o telemóvel ao scanner. Activa a saída de teclado e posiciona o cursor no campo correcto do software de destino (por exemplo, uma folha de cálculo, ERP ou aplicação de inventário). O ScanLink não valida artigos, quantidades ou regras do software de destino: apenas introduz texto e, opcionalmente, Enter.

O botão **Parar** desliga a captura da câmara no telemóvel. O botão **Desactivar teclado** no painel impede novas introduções no computador. Para terminar o servidor, escolhe **Sair do ScanLink** na bandeja.

### Leituras duplicadas

O scanner verifica a imagem aproximadamente a cada 150 ms, além do processamento. Nas definições do scanner móvel, escolhe Rápido (1 leitura), Equilibrado (3, predefinido) ou Rigoroso (5). A preferência é guardada no navegador. A confirmação exige leituras consecutivas do mesmo valor e formato; EAN-13, EAN-8 e UPC-A têm validação adicional do dígito de controlo. Leituras ambíguas são rejeitadas.

Depois de enviar um código, todos os códigos ficam bloqueados até a câmara não detectar nenhum durante pelo menos 800 ms. Retira a etiqueta antes de apresentar outra, mesmo que seja diferente. Erros do detector não contam como ausência. A entrada manual não utiliza esse bloqueio. Uma perda prolongada de detecção por desfocagem pode permitir nova leitura; a protecção reduz falsos positivos, mas não os elimina. Não há garantia de entrega exactamente uma vez.

### PIN e sessões

O PIN é guardado em `config.json` e permanece após reiniciar. Podes definir seis dígitos (incluindo zeros iniciais) ou gerar um novo PIN no painel. Alterar o PIN revoga todas as sessões existentes. Após dez tentativas incorrectas numa janela de 60 segundos, o servidor bloqueia temporariamente novas autenticações; o limite é global. Existe um máximo de 256 sessões por execução.

O navegador guarda um token de sessão localmente, separado por origem (IP e porta). Os tokens são mantidos em memória no servidor e deixam de ser válidos após reiniciar. Pode ser necessário tentar enviar um código para o navegador detectar a sessão expirada e voltar a pedir o PIN. O PIN nunca precisa de aparecer no endereço.

## Certificados e segurança

O ScanLink cria uma CA local exclusiva e gera um certificado de servidor válido por 90 dias a cada arranque, incluindo os IPv4 detectados e os endereços de loopback. Se o IP mudar, reinicia a aplicação; a CA existente é reutilizada e o telemóvel não precisa de voltar a instalá-la se continuar a confiar nela.

- `ca.pem`: certificado público da autoridade; único ficheiro a transferir para o telemóvel.
- `ca-key.pem`: chave privada da autoridade; nunca partilhar, publicar ou incluir no instalador.
- `cert.pem`: certificado do servidor e cadeia pública.
- `key.pem`: chave privada do servidor; nunca partilhar.

A CA concede confiança aos certificados que emitir, não apenas ao ScanLink. Protege o computador e o directório de dados; as chaves são ficheiros PEM e não existe armazenamento criptográfico dedicado nesta versão. O PIN também é guardado localmente em texto simples. Não exponhas as portas à Internet, não configures encaminhamento de portas no router e não uses redes públicas ou não confiáveis. Desactiva a saída de teclado quando não estiveres a trabalhar. Remove a confiança na CA do telemóvel quando deixares de utilizar a instalação.

O painel administrativo escuta apenas em loopback e valida Host e Origin para pedidos de alteração. A página HTTP serve configuração e certificado público; a autenticação e os códigos são enviados pelo serviço HTTPS/WSS. Os códigos recebidos são limitados a 512 bytes e não podem conter caracteres de controlo. O Enter, quando activo, é acrescentado separadamente.

## Compilação a partir do código-fonte

### Windows

Instala o Rust estável através de https://rustup.rs/ e o Visual Studio Build Tools com a carga de trabalho de desenvolvimento C++ para desktop e Windows SDK. Abre um CMD na pasta que contém `Cargo.toml`.

```cmd
rustc --version
cargo --version
cargo check
cargo build --release
```

A primeira compilação precisa de Internet para obter dependências, salvo se já estiverem em cache. O executável é criado em `target\release\scanlink.exe`. Para desenvolvimento, usa `cargo run`; para execução sem consola, usa o binário release. As páginas HTML são incorporadas na compilação, portanto alterações ao HTML exigem recompilar.

```cmd
target\release\scanlink.exe
```

Para guardar erros de compilação:

```cmd
cargo build --release > build.log 2>&1
```

O ZIP não contém um executável pré-compilado nem `Cargo.lock`. Para uma distribuição reproduzível, conserva o `Cargo.lock` gerado após a primeira compilação validada e usa `cargo build --release --locked` nas compilações seguintes.

### Linux (experimental)

Num ambiente Debian/Ubuntu/Zorin, instala Rust e as ferramentas de compilação; o Enigo pode exigir bibliotecas de desenvolvimento X11, como `libxdo-dev`, conforme o backend. Exemplo de preparação:

```bash
sudo apt install build-essential pkg-config libxdo-dev
cargo build --release
./target/release/scanlink
```

A execução é por terminal; termina com Ctrl+C. A compilação e a injecção de teclado devem ser validadas no ambiente alvo.

## Criar o instalador NSIS

1. Instala NSIS através de https://nsis.sourceforge.io/Download ou `winget install --id NSIS.NSIS -e`.
2. Encerra todas as instâncias do ScanLink.
3. Na raiz do projecto, executa:

```cmd
cargo build --release
"C:\Program Files (x86)\NSIS\makensis.exe" installer.nsi
```

Se o NSIS estiver noutro directório, ajusta o caminho ou usa `makensis installer.nsi` quando estiver no PATH.

O resultado é `ScanLink-Setup-0.1.0.exe`, na raiz do projecto. O script inclui apenas o executável release, cria o atalho no menu Iniciar, regista a desinstalação e oferece a execução no final. A instalação é por utilizador. Não inclui certificados, configurações ou logs. Testa numa máquina limpa antes de distribuir.

### Actualizar ou desinstalar

Fecha o ScanLink antes de substituir o executável ou desinstalar. O instalador preserva o directório de dados separado. A desinstalação remove o programa e o atalho, mas não elimina certificados, PIN ou logs. Para uma remoção completa, retira primeiro a confiança na CA dos dispositivos emparelhados, encerra a aplicação e elimina manualmente o directório de dados. Esta operação é irreversível sem backup.

## Dados e logs

Windows: `%LOCALAPPDATA%\ScanLink`. Linux: `~/.local/share/scanlink`.

```text
ScanLink/
├── certificates/
│   ├── ca.pem
│   ├── ca-key.pem
│   ├── cert.pem
│   └── key.pem
├── logs/
│   └── scanlink.log
├── config.json
└── instance.lock
```

O ficheiro `instance.lock` é utilizado para impedir duas instâncias simultâneas; a existência do ficheiro, por si só, não significa que a aplicação esteja em execução. Não o apagues enquanto a aplicação estiver activa.

Para abrir os logs, usa **Consultar logs** na bandeja ou executa:

```cmd
notepad "%LOCALAPPDATA%\ScanLink\logs\scanlink.log"
```

Os logs incluem directório de dados, IPs detectados, emissão de certificados, downloads da CA, ligações WebSocket, autenticação, alterações do PIN, falhas de teclado, falhas de inicialização e encerramento. Os timestamps são apresentados em UTC. O código não regista intencionalmente PINs, tokens ou códigos lidos; revê sempre os logs antes de partilhar, pois mensagens de erro e caminhos podem conter dados do ambiente.

Exemplos de mensagens:

```text
INFO Local IP candidates ordered by route
INFO TLS certificate issued for local addresses
INFO Starting ScanLink
INFO Device authenticated
INFO Scan injected successfully
WARN PIN rejected
ERROR Scan rejected or injection failed
INFO Shutdown requested
```

O ficheiro não tem rotação automática nesta versão. Arquiva ou remove logs antigos com a aplicação encerrada. Os erros que ocorrem antes da inicialização do logger podem aparecer apenas no popup ou terminal. Os erros da câmara são apresentados no navegador, não enviados automaticamente para o log do servidor.

## Arquitectura

```text
Telemóvel (HTML + JavaScript + BarcodeDetector)
    | HTTPS: PIN / token
    | WSS: código + token / resposta
    v
Servidor Rust (Axum + Tokio + Rustls)
    | validação, autorização, saída de teclado
    v
Enigo -> aplicação com foco no computador
```

O painel administrativo é um serviço separado, limitado a `127.0.0.1:8765`. A configuração inicial usa HTTP 8080; o scanner usa HTTPS 8443. As duas portas de rede escutam em todos os IPv4 locais. A câmara e a descodificação funcionam no telemóvel; não são enviados frames de vídeo ao computador.

### Estrutura do código-fonte

```text
scanlink/
├── Cargo.toml
├── installer.nsi
├── README.md
├── .gitignore
├── src/
│   ├── main.rs          # servidores, autenticação, teclado e logs
│   ├── certificates.rs  # IPs, CA e certificado TLS
│   └── windows_tray.rs  # bandeja, popups e ciclo de vida Windows
└── web/
    ├── desktop.html     # painel de administração
    ├── mobile.html      # scanner e autenticação
    └── setup.html       # configuração inicial e download da CA
```

### Dependências principais

| Biblioteca | Função |
| --- | --- |
| Axum / axum-server | HTTP, HTTPS e WebSocket |
| Tokio | Runtime assíncrono |
| Enigo | Simulação de teclado |
| rcgen / time | Emissão e validade dos certificados |
| if-addrs | Enumeração dos endereços locais |
| rand | PINs e tokens aleatórios |
| serde / serde_json | Configuração e mensagens JSON |
| tracing / tracing-appender / tracing-subscriber | Logs |
| fs2 | Bloqueio de instância |
| qrcode | QR Code SVG |
| tray-icon / tao / open | Integração Windows |

### Endpoints internos

| Serviço | Método e caminho | Função |
| --- | --- | --- |
| Administração | GET `/` | Painel |
| Administração | GET `/status` | IPs, PIN, teclado, Enter e histórico |
| Administração | GET `/qr?ip=...` | QR de configuração |
| Administração | POST `/pin` | Guardar PIN ou gerar novo se vazio |
| Administração | POST `/arm` | Alternar saída de teclado |
| Administração | POST `/enter` | Alternar Enter |
| Configuração | GET `/` | Instruções iniciais |
| Configuração / scanner | GET `/ca.crt` | CA pública |
| Scanner | GET `/` ou `/setup` | Scanner ou configuração |
| Scanner | POST `/login` | Autenticar PIN e obter token |
| Scanner | GET `/ws` | Upgrade WebSocket |

O login recebe JSON `{"pin":"123456"}` (exemplo fictício) e devolve um token em caso de sucesso. Cada mensagem WebSocket contém `token` e `code`. A resposta `ok` indica que o servidor concluiu a simulação de teclado; `unauthorized`, `keyboard disabled`, `invalid code` e outras mensagens indicam falhas. Não constitui uma API pública estável.

## Resolução de problemas

| Sintoma | Acção recomendada |
| --- | --- |
| IP seleccionado não é o da rede | Escolhe outro IP no painel; compara com `ipconfig`. |
| Telemóvel não abre a página | Confirma IP, rede, firewall, isolamento de clientes Wi-Fi e portas. |
| `ERR_CERT_AUTHORITY_INVALID` | Instala e confia na CA correcta; reabre o navegador. |
| Certificado não corresponde ao IP | Reinicia ScanLink após mudança de rede e usa um IP detectado. |
| Câmara indisponível | Confirma HTTPS confiável, permissões e suporte a `BarcodeDetector`. |
| PIN incorrecto ou sessão expirada | Confirma PIN actual; tenta novamente após o limite temporário. |
| Código não aparece no PC | Activa teclado, coloca foco no destino e testa envio manual. |
| Código aparece várias vezes | Retira o código da câmara, verifica iluminação e se há outros scanners activos. |
| Executável sem janela | Comportamento esperado em release; procura o ícone junto ao relógio. |
| Popup de falha ao iniciar | Consulta logs e verifica portas, permissões e integridade da CA. |
| CA incompleta | Restaura o par CA/chave do backup; não substituas apenas uma metade. |
| Instalador não encontra executável | Compila com `cargo build --release` antes do NSIS. |

### Diagnóstico de rede no Windows

```cmd
ipconfig
netstat -ano | findstr ":8765"
netstat -ano | findstr ":8080"
netstat -ano | findstr ":8443"
```

Verifica se os processos que ocupam as portas pertencem ao ScanLink. Se necessário, um administrador pode criar regras de entrada TCP 8080 e 8443 limitadas ao perfil privado e à sub-rede local. Não abras a porta administrativa à rede. O scanner pode falhar mesmo com Wi-Fi activo se a rede de convidados impedir comunicação entre dispositivos.

### Reportar um erro

Inclui versão, sistema operativo, navegador mobile, passos para reproduzir, comportamento esperado e observado, mensagem do popup, excerto relevante de `scanlink.log` e `build.log` quando aplicável. Não envies chaves privadas, PIN, tokens ou dados de inventário confidenciais. Capturas de ecrã devem ocultar esses elementos.

## Testes de aceitação

Antes de distribuir, verifica numa máquina Windows limpa:

- [ ] Compilação release e criação do instalador NSIS.
- [ ] Instalação sem Rust, Cargo ou mkcert no computador de destino.
- [ ] Popup, bandeja, definições e encerramento.
- [ ] Segunda instância impedida.
- [ ] IP correcto ou selecção manual do adaptador.
- [ ] QR Code, download e instalação da CA no telemóvel.
- [ ] PIN correcto, PIN incorrecto, limite de tentativas e revogação.
- [ ] Envio manual e leitura real com Enter activo e inactivo.
- [ ] Código mantido à frente da câmara sem repetição e releitura após retirar.
- [ ] Reinício com PIN e CA preservados; nova autenticação quando necessária.
- [ ] Mudança de IP seguida de reinício sem reinstalar a CA.
- [ ] Logs, actualização e desinstalação sem perda inesperada dos dados.

## Limitações

- A leitura contínua depende de `BarcodeDetector`; formatos suportados dependem do navegador.
- A confiança na CA mobile é manual; não pode ser instalada silenciosamente pelo servidor.
- A detecção de IP e a emissão TLS ocorrem no arranque; mudanças de rede exigem reinício.
- A saída de teclado e o histórico não são persistidos; teclado começa desactivado e Enter activo.
- Não existe confirmação de que o software de destino processou o código, apenas da simulação de teclado.
- Não há rotação automática de logs, actualização automática, instalador Linux, nem garantia de suporte Wayland/iOS.
- Não existe licença de distribuição definida no projecto; a publicação do código deve ser acompanhada da escolha de licença e revisão das licenças das dependências.

## Estado desta distribuição

Esta edição mantém a implementação do protótipo 0.3.1 e reinicia a numeração para 0.1.0. A compilação Rust e a geração do instalador NSIS precisam de ser validadas no Windows para esta edição. O ZIP contém código-fonte, não um instalador compilado.


## Identidade visual

Os recursos em `assets/` incluem SVG, PNG, ICO e ICNS. O `build.rs` incorpora o ICO no executável Windows; o NSIS utiliza o mesmo ícone no instalador e desinstalador. A bandeja utiliza RGBA incorporado e as interfaces web servem `/favicon.svg`. Os recursos PNG e ICNS estão preparados para futuros pacotes Linux e macOS, ainda não implementados.


## Página pública

O `index.html` na raiz é uma página estática de apresentação, compatível com GitHub Pages. Activa Pages nas definições do repositório, seleccionando a branch publicada e a pasta `/ (root)`. O scanner real continua a ser servido pela aplicação Rust na rede local.
