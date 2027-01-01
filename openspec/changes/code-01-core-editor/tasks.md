Referência do mide: clone raso em uma pasta temporária (`git clone --depth 1
https://github.com/fabioaacarneiro/mide`). "mide:" abaixo é o caminho dentro dele.

## 1. Medição
- [x] 1.1 (feito em 0.15.232, os números no code-03) `tools/code-bench` (novo): gera o corpus (1 milhão de linhas, 50 MB, projeto de 5 mil
      arquivos), roda o gcode na sessão oculta pelo `GLOVE_DEBUG_CTL` e mede a janela pronta, o preparo
      do quadro na CPU (p50/p99) ao digitar e rolar, a memória e os quadros parado. Escreve um relatório
      em texto. O gcode registra os tempos com `GLOVE_CODE_TRACE=1`.

## 2. O componente de código no glove-ui
- [x] 2.1 `ui/crates/ui/src/code/doc.rs`: documento em `ropey`, cursores (`Vec<Selection>`, o primeiro é
      o principal), desfazer por edições agrupadas (do mide-ui `kit/textarea.rs`: `Change`,
      `last_change`), versão e modificado. Testes sem janela.
- [x] 2.2 Movimentos e edições com vários cursores: caractere, palavra, linha, página, início e fim,
      seleção por Shift, apagar, colar com vários cursores (um trecho por cursor quando o número bate).
      Testes.
- [x] 2.3 `code_view`: só as linhas visíveis, o cache de linhas moldadas por (linha, versão), números de
      linha, linha atual, seleção, cursores piscando (sem redesenhar parado: o piscar usa um timer),
      rolagem suave pela GPU e linhas longas em pedaços.
- [x] 2.4 Decorações: cores por trecho, sublinhados ondulados, texto no fim da linha, marcas na margem e
      a API para os outros pedirem (como o `Decorations` do mide-ui).
- [x] 2.5 Mouse: clique, arrastar, clique duplo e triplo, Alt+clique (mais um cursor) e
      Shift+Alt+arrastar (seleção em coluna).
- [x] 2.6 Versão do kit, testes do kit, push do glove-ui.

## 3. O app
- [x] 3.1 `crates/code` (glove-code) no workspace e no `glove-apps` (nomes `gcode` e `glove-code`);
      `core/` e `ui/` como no design.
- [x] 3.2 Do mide: `src/code/project.rs` (Ir para arquivo), `search.rs` (busca no projeto), `edit.rs`
      (comentar, duplicar e mover linhas), `panes.rs` (divisão), `session.rs`, `lang.rs` +
      `highlight.rs` (realce próprio), `icons.rs` + `file_icons_gen.rs`. Ajustar ao rope e manter os
      testes.
- [x] 3.3 Do mide: `config.rs`, `settings_json.rs`, `jsonc.rs`, `zed.rs`. Pasta `~/.config/glove/code/`
      e importação também do `settings.json` do VS Code (só as chaves equivalentes; tabela no código).
- [x] 3.4 Janela: árvore de arquivos (referência: mide `bin/mide-code/tree.rs`), abas, divisão, barra de
      status (linha:coluna, linguagem, recuo, fim de linha, codificação), vigiar a pasta (inotify) e
      recarregar o arquivo mudado por fora quando não há alterações.
- [x] 3.5 Paleta de comandos (Ctrl+Shift+P), Ir para arquivo (Ctrl+P), Ir para linha (Ctrl+G), buscar e
      substituir no arquivo (Ctrl+F e Ctrl+H, com expressão regular, diferenciar maiúsculas e palavra
      inteira) e no projeto (Ctrl+Shift+F). Os atalhos do VS Code são o padrão.
- [x] 3.6 Preferências em janela própria (`open_dialog_window`), seções numa barra lateral como nas IDEs
      grandes; gravam no `settings.json`; "Abrir settings.json".
- [x] 3.7 Terminal integrado (Ctrl+`) com o emulador do `crates/term` (expor como biblioteca se faltar),
      com abas e o shell na pasta do projeto.
- [x] 3.8 Arquivos: salvar mantendo permissões e links (como o Editor, v0.15.202), Salvar como,
      codificação e fim de linha, salvar automático (opção), pedir ao fechar com alterações (diálogo em
      janela própria).

## 4. Linha de comando
- [x] 4.1 Os argumentos `.`, pasta, `arquivo:linha:coluna`, `-n`, `-r`, `-w`, `-d a b`, `-` (entrada
      padrão), `--version`, `--help`. Testes do analisador.
- [x] 4.2 O socket em `$XDG_RUNTIME_DIR/glove-code.sock`, o pedido em JSON e a resposta do `--wait`; o
      socket morto é apagado. Teste com dois processos.

## 5. Fim
- [x] 5.1 `.desktop` (tipos de código e "Abrir com"), ícone, Ajuda `app-code.md` (pt e en),
      traduções em `locales/en.po`.
- [x] 5.2 Verificar as metas do proposal com o `tools/code-bench` e anotar os números aqui; cpu-audit;
      testes; versão do Glove OS.

## Feito em 0.15.211
- Medido à mão na sessão oculta (llvmpipe, pintura na CPU): parado com o cursor piscando 0,4% de
  um núcleo; abrir e colorir 200 mil linhas (10 MB) 0,23 s de CPU; 8 letras digitadas nesse
  arquivo 0,35 s de CPU no total (as cores do arquivo inteiro de novo; o incremental vem com o
  tree-sitter no code-03); memória 130–190 MB.
- Ficou para o code-02: a divisão do editor (panes) e o `tools/code-bench` (1.1).
- O realce de 3.2 é o próprio (lang.rs + highlight.rs); os ícones de arquivo são os do glove-paint.

## Auditoria de 2026-12-31 (Glove Code 1.5.12): o foco nos grupos, no terminal e no Claude

- [x] O caminho no alto (breadcrumbs) aparece em todos os grupos do split, não só no do teclado: o
      texto não sobe e desce mais ao trocar de grupo.
- [x] O cursor aparece em todos os grupos; sem o teclado, mais apagado e parado (onde o texto vai cair
      ao clicar). O do terminal sem o teclado fica vazado.
- [x] Quem recebe o teclado tem uma borda fina da cor da aba ativa, quando há mais de um lugar que
      poderia recebê-lo: o grupo do editor (com o split), o terminal ou o painel do Claude.
- [x] Só o lugar ativo recebe o que é digitado (conferido com o split, o terminal e o Claude abertos:
      cada texto caiu só onde estava o foco). Ctrl+Alt+I com o terminal em foco agora leva o teclado
      para a caixa do Claude (antes abria o painel e o teclado ficava no terminal).

## Auditoria de 2026-12-31 (Glove Code 1.5.13): o projeto abre como foi deixado

- [x] Cada projeto guarda como ficou ao fechar (`~/.local/state/glove/code-projects/<nome>-<hash>.json`):
      as abas, o cursor e a rolagem de cada arquivo, a prévia do Markdown ou do SVG (ao lado ou sozinha),
      os grupos do split com a proporção de cada um e as abas de cada grupo, o grupo com o teclado e as
      pastas abertas na árvore. Antes só havia uma sessão para tudo, usada só com o `gcode` sem argumentos,
      e sem o split, a prévia, o cursor nem a rolagem.
- [x] Volta ao abrir o projeto numa janela sem arquivos abertos, de qualquer jeito: `gcode` sozinho,
      `gcode pasta`, os recentes, Abrir Pasta. Um arquivo que sumiu fica de fora (e o seu grupo, se ficou
      vazio). Desligado com a preferência de reabrir a sessão. (Conferido: split com a prévia do HELP.md
      e o pom.xml rolado, fechado e aberto com `gcode minha-api`: voltou igual.)
- [x] (1.5.14) O × de fechar a aba no tema escuro saía preto: o modo escuro trocava o traço claro por
      grafite. Agora é desenhado na cor do tema (claro), como o cursor.
- [x] (1.5.16) F5 num arquivo que não roda sozinho (uma tela `.gform`, o Cargo.toml, um README) roda o
      projeto do arquivo: `cargo run` (Cargo), `go run .` (Go), `npm start` (package.json com start); o
      teste (Ctrl+F5 de teste) usa `cargo test`, `go test ./...`, `npm test`. Antes dizia "Não sei executar
      arquivos de XML". Com o glove-ui 0.2.227, o Design mostra as telas com `<style>` (o CSS das telas) e
      completa `<style>` e `class`. (Conferido com a Calculadora portada: as três telas no Dividido e o F5
      com o classic.gform na frente abriu `cargo run` na pasta do projeto.)
- [x] (1.5.17) A rolagem não voltava no arquivo da frente quando o cursor tinha ficado lá em cima (rolar
      não move o cursor): pôr o cursor de volta mandava a vista mostrá-lo. Agora a rolagem fica como
      estava. A prévia do Markdown (ao lado ou sozinha) guarda o seu lugar, o trecho do texto no alto,
      e o zoom: volta ao mesmo ponto em qualquer largura da janela. (Conferido com um guia de 5157
      linhas: o texto voltou na linha 380 com o cursor na 1; a prévia sozinha, na mesma etapa.)
- [x] (1.5.18) O estilo das telas fica em arquivo próprio (`<style src="../styles/x.css"/>`, glove-ui 0.2.228):
      o Design lê o `.css` da pasta da tela e desenha de novo quando ele muda. (Conferido: mudar a cor das
      operações em styles/modern-dark.css da Calculadora mudou o Design aberto.)
- [x] (1.5.19) Projeto novo "App com Glove Forms" já vem com `styles/main.css`, ligado à tela por
      `<style src>` (a cor do status sai do .gform para o CSS, como exemplo). "Nova tela" num projeto
      cria `styles/<nome>.css` ao lado (screens/x.gform → styles/x.css), com um começo comentado; um
      .css que já existe é mantido. Com o glove-ui 0.2.229: `<screen resize="scale">` (a tela cresce
      por igual com a janela) e o Design trava a prévia de uma tela com `resizable="no"`.
- [x] (1.5.20) No Design, um atributo com valores fixos não se digita: é uma lista (sim/não, visible,
      resize, correntes, orientação, lado, papel; "—" tira o atributo). Tamanho, cor e alinhamento
      ficam no campo, com uma lista ▾ ao lado. O completar do .gform usa a mesma tabela do kit
      (`glove_ui::form::choices`, glove-ui 0.2.230). (Conferido: resizable → no pela lista mudou o
      arquivo e travou a prévia.)
- [x] (1.5.21) glove-ui 0.2.231: as telas .gform conhecem o `<output>` (a saída de um comando, do
      Utilitário de Rede), e o Enter clica o botão padrão ao rodar a tela.
- [x] (1.5.22) glove-ui 0.2.232: o `<segmented>` nas telas, e a prévia de uma tela com
      `look="classic|modern|modern-dark"` no visual dela, qualquer que seja o do editor (a
      clássica do Utilitário de Rede saía escura no editor escuro; a clara, com abas escuras).
