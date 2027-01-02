# Index — Explorador de arquivos do RedstoneOS

Index é o explorador gráfico do RedstoneOS. A interface mantém os controles de navegação na barra superior e mostra abaixo uma lista de itens com ícones e tipo.

## Navegação

- Clique em uma pasta uma vez para selecioná-la e duas vezes rapidamente para abri-la.
- Use `<` para ir ao diretório pai e `/` para voltar à raiz.
- As setas movem a seleção; `Enter` abre a pasta selecionada.
- `Page Up` e `Page Down` percorrem a lista. A barra lateral direita permite saltar para uma posição da lista.
- `Esc` fecha o Index.

O SDK e o protocolo atual de eventos do compositor não entregam eventos de roda do mouse nem movimento com estado do botão para arraste. Por isso, a rolagem nesta versão usa teclado e a barra clicável.

## Ícone de pasta

O Anvil rasteriza `assets/folder.svg` e instala o resultado em `/apps/system/index/assets/folder.argb`. O Index lê essa imagem na inicialização e a desenha nas linhas de diretório.
