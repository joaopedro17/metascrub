## Português do Brasil. Mesmas mensagens de en.ftl. Os destinos ("a limpeza
## vai remover", "fica: …") não concordam com o item encontrado, que pode ser
## masculino ou feminino. Em português, 0 cai na forma "one", por isso os
## plurais têm uma variante [0].

## O que foi encontrado

finding-gps-location = Local onde foi criado
finding-person-name = Nome de uma pessoa (autor, artista ou proprietário)
finding-device-serial = Número de série da câmera ou do aparelho
finding-file-path = Um caminho de arquivo do computador que o criou
finding-download-url = O endereço da internet de onde foi baixado
finding-thumbnail = Uma pequena imagem de prévia (pode mostrar o original antes de cortes ou edições)
finding-hidden-image = Imagens extras escondidas (como mapas de profundidade)
finding-trailing-data = Dados escondidos adicionados depois do conteúdo do arquivo (como o vídeo de uma Motion Photo)
finding-tracked-changes = Alterações controladas (podem conter texto apagado)
finding-comment = Um comentário
finding-embedded-file = Outro arquivo incorporado dentro dele
finding-macros = Macros ou scripts (programas que podem rodar quando o arquivo é aberto)
finding-earlier-versions = Versões anteriores do documento (podem incluir texto removido)
finding-unread-file = Um arquivo interno que o MetaScrub não consegue ler, mantido como está (ainda pode conter informações escondidas)
finding-symbolic-link = Um atalho (link simbólico) interno, mantido e não seguido
finding-form-data = Valores digitados em campos de formulário
finding-text-track = Legendas ou títulos de capítulos, que o MetaScrub não verifica
finding-hidden-content = Conteúdo oculto (texto, planilhas ou slides ocultos, ou anotações do orador)
finding-junk-file = Um arquivo-lixo deixado pelo sistema operacional (pode guardar miniaturas, nomes de arquivos ou endereços de download)
finding-description = Um título, legenda ou palavras-chave
finding-organization = Nome de uma empresa ou organização
finding-custom-property = Uma propriedade personalizada (detalhes extras adicionados por um programa ou pessoa)
finding-file-attribute = Dados extras que o sistema de arquivos guarda junto com o arquivo
finding-device-model = Marca e modelo de um aparelho (câmera, celular, impressora)
finding-software = Programa ou aplicativo usado
finding-timestamp = Data e hora
finding-file-name = O nome do arquivo (mostra quando foi feito, ou qual celular ou aplicativo o fez)
finding-document-id = Um ID único que pode ligar cópias deste arquivo
finding-unknown-metadata = Metadados que o MetaScrub não reconhece
finding-color-profile = Perfil de cor
finding-orientation = Configuração de rotação
finding-cover-art = Imagem de capa (do álbum ou do audiolivro)
finding-technical-info = Detalhes técnicos (codificação, configurações, estatísticas)
finding-extension-mismatch = A extensão do nome do arquivo não corresponde ao tipo real do arquivo
finding-other = Outros metadados

risk-high = Risco alto
risk-medium = Risco médio
risk-low = Risco baixo

## O que acontece com ele

disposition-remove =
    { $tense ->
        [future] a limpeza vai remover
        [conditional] a limpeza removeria
       *[past] a limpeza removeu
    }
disposition-reset =
    { $tense ->
        [future] a limpeza vai trocar por um valor neutro
        [conditional] a limpeza trocaria por um valor neutro
       *[past] a limpeza trocou por um valor neutro
    }
disposition-remove-or-reset =
    { $tense ->
        [future] a limpeza vai remover ou trocar por um valor neutro
        [conditional] a limpeza removeria ou trocaria por um valor neutro
       *[past] a limpeza removeu ou trocou por um valor neutro
    }
disposition-junk-left = fica como está: --remove-junk remove isso
disposition-name-left = fica como está: --rename troca o nome
disposition-keep-to-render = fica: o arquivo precisa disso para ser exibido corretamente
disposition-keep-standard-profile = fica: é um perfil padrão, que não revela nada
disposition-keep-asked = fica: você pediu para manter
disposition-keep-not-written = fica: nenhuma cópia deste arquivo é gravada
disposition-keep-to-play = fica: o arquivo precisa disso para tocar corretamente (duração, busca, volume, pontos de marcação ou loops)
disposition-keep-part-of-image = fica: faz parte da imagem e não mostra nada que a imagem não mostre
disposition-warn = não dá para corrigir automaticamente
disposition-blocks = precisa da sua decisão

decision-tracked-changes = Alterações controladas podem esconder texto apagado. Limpe de novo com --accept-changes (mantém o texto como está agora) ou --reject-changes (volta ao texto de antes das alterações).

## Valores

value-fields =
    { $count } { $count ->
        [0] campos
        [one] campo
       *[other] campos
    }
value-changes =
    { $count } { $count ->
        [0] alterações
        [one] alteração
       *[other] alterações
    }
value-earlier-versions =
    { $count } { $count ->
        [0] versões anteriores
        [one] versão anterior
       *[other] versões anteriores
    }
value-scripts =
    { $count } { $count ->
        [0] scripts
        [one] script
       *[other] scripts
    }
size-bytes = { $count } bytes
orientation-upright = na posição normal
orientation-180 = girada 180°
orientation-clockwise = girada 90° no sentido horário
orientation-counterclockwise = girada 90° no sentido anti-horário
orientation-mirrored = espelhada
orientation-unknown = desconhecida

## Tipos de arquivo

format-jpeg = imagem JPEG
format-png = imagem PNG
format-webp = imagem WebP
format-pdf = documento PDF
format-docx = documento do Word
format-xlsx = pasta de trabalho do Excel
format-pptx = apresentação do PowerPoint
format-zip = arquivo ZIP
format-tar = arquivo TAR
format-gzip = arquivo compactado com gzip
format-mp4 = vídeo MP4
format-mov = vídeo QuickTime
format-m4a = áudio MPEG-4
format-mp3 = áudio MP3
format-flac = áudio FLAC
format-ogg = áudio Ogg
format-gif = imagem GIF
format-bmp = imagem BMP
format-tiff = imagem TIFF
format-dng = foto raw DNG
format-mkv = vídeo Matroska
format-webm = vídeo WebM
format-odt = texto OpenDocument
format-ods = planilha OpenDocument
format-odp = apresentação OpenDocument
format-odg = desenho OpenDocument
format-epub = e-book EPUB
format-wav = áudio WAV
format-heic = imagem HEIC
format-avif = imagem AVIF
format-compound = arquivo do Office em formato antigo ou protegido por senha
format-folder = pasta
format-file = arquivo

## O que aconteceu com cada arquivo

outcome-skipped = ignorado: { $reason }
outcome-failed = falhou: { $reason }
outcome-needs-decision = precisa da sua decisão
outcome-copied = copiado sem limpeza: o MetaScrub não consegue ler este tipo de arquivo, então ele ainda pode conter informações escondidas
outcome-would-copy = seria copiado sem limpeza: o MetaScrub não consegue ler este tipo de arquivo, então ele ainda pode conter informações escondidas
outcome-removed = removido: um arquivo-lixo deixado pelo sistema operacional
outcome-would-remove = seria removido: um arquivo-lixo deixado pelo sistema operacional
outcome-verified = nenhum metadado escondido
outcome-remaining = ainda contém metadados escondidos
outcome-nothing-found = Nenhum metadado escondido encontrado.

skip-old-office = arquivos do Office em formato antigo (.doc, .xls, .ppt) ou protegidos por senha não são compatíveis
skip-unsupported = arquivos do tipo { $format } ainda não são compatíveis
skip-unknown = o MetaScrub não consegue ler este tipo de arquivo
skip-not-regular = não é um arquivo comum
skip-symbolic-link = é um atalho (link simbólico), que não é seguido
skip-already-cleaned = parece já ter sido limpo
skip-encrypted = está criptografado

failure-io = não foi possível ler o arquivo
failure-malformed = o arquivo está danificado ou não é o que diz ser
failure-limit = o arquivo passa dos limites de segurança do MetaScrub
failure-unsupported = o arquivo usa um recurso que o MetaScrub não consegue tratar com segurança, então ficou como está
failure-unsafe-path = ele contém um arquivo cujo caminho leva para fora dele (como ../), o que poderia sobrescrever outros arquivos ao extrair, então ficou como está
failure-cancelled = cancelado antes de terminar
failure-incomplete = O MetaScrub verificou a cópia limpa e ela ainda tinha informações escondidas, então nada foi gravado. Isso é um erro no MetaScrub; por favor, informe

checksum = SHA-256
checksum-before = SHA-256 antes
checksum-after = SHA-256 depois

## Linha de resumo, com as partes separadas por vírgulas

summary-inspected =
    { $count } { $count ->
        [0] arquivos inspecionados
        [one] arquivo inspecionado
       *[other] arquivos inspecionados
    }, { $metadata } com metadados escondidos
summary-cleaned =
    { $count } { $count ->
        [0] arquivos limpos
        [one] arquivo limpo
       *[other] arquivos limpos
    }
summary-would-clean =
    { $count } { $count ->
        [0] arquivos seriam limpos
        [one] arquivo seria limpo
       *[other] arquivos seriam limpos
    }
summary-copied =
    { $count } { $count ->
        [0] copiados
        [one] copiado
       *[other] copiados
    } sem limpeza
summary-would-copy =
    { $count } { $count ->
        [0] seriam copiados
        [one] seria copiado
       *[other] seriam copiados
    } sem limpeza
summary-junk-removed =
    { $count } { $count ->
        [0] arquivos-lixo removidos
        [one] arquivo-lixo removido
       *[other] arquivos-lixo removidos
    }
summary-junk-would-remove =
    { $count } { $count ->
        [0] arquivos-lixo seriam removidos
        [one] arquivo-lixo seria removido
       *[other] arquivos-lixo seriam removidos
    }
summary-verified =
    { $count } { $count ->
        [0] arquivos verificados
        [one] arquivo verificado
       *[other] arquivos verificados
    } sem metadados, { $remaining } ainda com metadados escondidos
summary-skipped =
    { $count } { $count ->
        [0] ignorados
        [one] ignorado
       *[other] ignorados
    }
summary-decisions =
    { $count } { $count ->
        [0] precisam
        [one] precisa
       *[other] precisam
    } da sua decisão
summary-failed =
    { $count } { $count ->
        [0] falharam
        [one] falhou
       *[other] falharam
    }
summary-cancelled =
    { $count } { $count ->
        [0] não processados
        [one] não processado
       *[other] não processados
    } porque a execução foi interrompida

hint-values-hidden = Os valores estão ocultos para que este relatório possa ser compartilhado com segurança. Use --show-values para vê-los.
hint-attributes = Com --in-place ou --output, o MetaScrub remove o que o sistema de arquivos guarda junto com o arquivo, mesmo sem conseguir lê-lo.
hint-junk = Arquivos-lixo podem ser removidos com --remove-junk, junto com --in-place ou --output.
hint-name = Nomes de arquivo que mostram uma data, celular ou aplicativo podem ser trocados por nomes neutros (como image-001.jpg) com --rename.
limitations = O MetaScrub remove apenas metadados escondidos. Ele não remove o que está visível no arquivo (rostos, lugares, texto) e não torna você anônimo.

## Linha de comando

stopping = Parando depois dos arquivos em andamento. Pressione Ctrl+C de novo para parar agora.
error-remove-junk = --remove-junk precisa de --in-place (para apagar os arquivos-lixo) ou --output (para deixá-los fora da cópia). Sem eles, o MetaScrub nunca altera suas pastas.
error-folder = '{ $path }' é uma pasta. Use -r para processar pastas e tudo o que há dentro delas.
log-written = Log de diagnóstico gravado em
log-not-created = não foi possível criar o arquivo de log
log-level = METASCRUB_LOG precisa ser off, error, warn, info, debug ou trace

## Aplicativo

app-drop-here = Solte arquivos ou pastas aqui para ver o que está escondido neles
app-drop-release = Solte para inspecionar
app-choose-files = Escolher arquivos…
app-choose-folder = Escolher uma pasta…
app-add-more = Inspecionar outros arquivos…
app-clean = Limpar
app-cleaned-all = Limpo
app-stop = Parar
app-stopping = Parando depois dos arquivos em andamento…
app-busy = Espere a execução atual terminar, ou pare-a.
app-working = Trabalhando…
app-files = Arquivos
app-sort = Ordenar por
app-sort-name = Nome
app-sort-status = O que precisa de atenção
app-sort-found = Metadados escondidos encontrados
app-select-file = Selecione um arquivo para ver o que está escondido nele.
app-saved-as = Cópia limpa:
app-values-hidden = Os valores estão ocultos. Ative “Mostrar os valores escondidos” em Opções para vê-los.
app-status-found = Metadados escondidos encontrados
app-status-nothing = Nada escondido encontrado
app-status-cleaned = Limpo
app-status-would-clean = Seria limpo
app-status-copied = Copiado sem limpeza
app-status-would-copy = Seria copiado sem limpeza
app-status-removed = Arquivo-lixo removido
app-status-would-remove = Arquivo-lixo seria removido
app-status-verified = Sem metadados escondidos
app-status-remaining = Ainda tem metadados escondidos
app-status-skipped = Ignorado
app-status-failed = Falhou
app-status-needs-decision = Precisa da sua decisão
app-status-cancelled = Não processado
app-decision-accept = Aceitar as alterações e limpar
app-decision-reject = Rejeitar as alterações e limpar
app-options = Opções
app-close = Fechar
app-save-heading = Onde salvar os arquivos limpos
app-save-next = Ao lado dos originais (foto.clean.jpg)
app-save-folder = Em uma pasta
app-save-folder-choose = Escolher pasta…
app-save-folder-none = Nenhuma pasta escolhida ainda
app-save-in-place = Substituir os originais
app-save-in-place-note = Os originais são sobrescritos. O MetaScrub pergunta antes de fazer isso.
app-saving-next = As cópias limpas ficam ao lado dos originais.
app-saving-folder = As cópias limpas vão para:
app-saving-in-place = Os originais serão substituídos.
app-change = Alterar
app-keep-heading = Manter
app-keep-color-profile = Qualquer perfil de cor, não só os padrão
app-keep-file-times = A data atual nos arquivos limpos, em vez de 01/01/1980
app-keep-comments = Comentários em documentos do Office e PDF (todo autor aparece como “Author”)
app-keep-attachments = Arquivos anexados a documentos PDF
app-keep-book-info = O autor, a editora e o ISBN de e-books
app-keep-location = Onde mapas e imagens aéreas ficam na Terra (GeoTIFF); a localização de fotos sempre é removida
app-strip-orientation = Remover também a configuração de rotação (a imagem pode aparecer de lado)
app-more-heading = Mais
app-remove-junk = Apagar arquivos-lixo que o sistema operacional deixa nas pastas
app-remove-junk-note = Só ao salvar em uma pasta ou substituir os originais.
app-rename = Dar um nome neutro a arquivos cujo nome mostra uma data, celular ou aplicativo
app-show-values = Mostrar os valores escondidos
app-checksums = Mostrar as somas de verificação SHA-256
app-confirm-title = Substituir os arquivos originais?
app-confirm-body = Os originais serão sobrescritos pelas cópias limpas. Isso não pode ser desfeito.
app-confirm-yes = Substituir os originais
app-cancel = Cancelar
app-export-text = Salvar relatório como texto
app-export-json = Salvar relatório como JSON
app-exported = Relatório salvo em
app-about = Sobre
app-about-title = Sobre o MetaScrub
app-version = Versão
app-about-text = O MetaScrub remove metadados escondidos dos seus arquivos. Ele funciona só no seu computador: nunca se conecta à internet e nunca envia seus arquivos para lugar nenhum.
app-releases = Ver novas versões no GitHub
app-limits-title = O que o MetaScrub não faz
app-limit-visible = Remover o que se vê ou se ouve no próprio arquivo: rostos, lugares, placas, texto em uma imagem.
app-limit-watermarks = Remover marcas d'água invisíveis ou os vestígios que o sensor de uma câmera deixa nas fotos.
app-limit-anonymity = Tornar você anônimo.
app-limit-delete = Apagar os originais com segurança. Quando são substituídos, o conteúdo antigo ainda pode ser recuperado do disco.
app-limit-unreadable = Limpar arquivos que ele não consegue ler. Eles são copiados ou ignorados e sempre aparecem como não limpos.
app-limit-content = Remover o que um documento diz: o texto, texto oculto, anotações do orador ou valores de formulários.
