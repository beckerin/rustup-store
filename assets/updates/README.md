# Banners das atualizações

Coloque aqui as imagens dos cards da tela "Novidades". Qualquer proporção funciona:
a imagem é cortada para preencher o banner (largura total, 150px de altura), então
algo em torno de 800×250 fica bem.

Nomes esperados (veja `src/state/updates.rs`):

- `crimson-plunder.png`
- `minions.png`
- `hellforged.png`
- `etherborne.png`
- `the-cave.png`
- `luminous-vein.png`

Sem o arquivo, o card mostra um banner de cor com o título. O app confere os arquivos
ao iniciar, então reinicie depois de adicionar imagens.

O caminho é resolvido a partir da pasta do projeto, em tempo de compilação: serve para
`cargo run`. Um app distribuído vai precisar de outra forma de empacotar as imagens.
