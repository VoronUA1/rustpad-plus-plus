$ErrorActionPreference = 'Stop'
[Console]::InputEncoding = [Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

function New-PrintFont($Band) {
    $style = [Drawing.FontStyle]::Regular
    if ($Band.bold) { $style = $style -bor [Drawing.FontStyle]::Bold }
    if ($Band.italic) { $style = $style -bor [Drawing.FontStyle]::Italic }
    return [Drawing.Font]::new([string]$Band.font, [single]$Band.size, [Drawing.FontStyle]$style)
}

function Write-PrintBand($Surface, $Parts, $Font, $Top, $Height) {
    if ($Height -le 0) { return }
    $width = [single]($paper.width / 3)
    for ($i = 0; $i -lt 3; $i++) {
        $box = [Drawing.RectangleF]::new(($width * $i), $Top, $width, $Height)
        $format.Alignment = [Drawing.StringAlignment]$i
        $Surface.DrawString([string]$Parts[$i], $Font, [Drawing.Brushes]::Black, $box, $format)
    }
}

function Write-PrintPage($Surface, $Page) {
    $Surface.PageUnit = [Drawing.GraphicsUnit]::Point
    $Surface.TranslateTransform([single]$originX, [single]$originY)
    Write-PrintBand $Surface $Page.header $header 0 $layout.header_height
    $bottom = $paper.height - $layout.footer_height
    Write-PrintBand $Surface $Page.footer $footer $bottom $layout.footer_height
    $y = [single]$layout.header_height
    $Surface.FillRectangle($background, [single]0, $y, [single]$paper.width, [single]($bottom - $y))
    $format.Alignment = [Drawing.StringAlignment]::Near
    foreach ($line in $Page.lines) {
        $width = $Surface.MeasureString([string]$line, $body, [int]1048576, $format).Width
        $state = $Surface.Save()
        if ($width -gt $paper.width) {
            $Surface.ScaleTransform([single]($paper.width / $width), [single]1)
        }
        $Surface.DrawString([string]$line, $body, $foreground, [single]0, $y, $format)
        $Surface.Restore($state)
        $y += $layout.line_height
    }
}

$job = [Console]::ReadLine() | ConvertFrom-Json
$selection = $job.start -lt $job.end
$resources = [Collections.Generic.List[IDisposable]]::new()
try {
    if ($preview) {
        $paper = @{width = 540; height = 720; selection = $selection}
        $originX = $originY = 0
    } else {
        $document = [Drawing.Printing.PrintDocument]::new()
        $resources.Add($document)
        $document.DocumentName = $job.title
        $printer = $document.PrinterSettings
        if ($selection) { $printer.PrintRange = [Drawing.Printing.PrintRange]::Selection }
        if (-not $immediate) {
            $dialog = [Windows.Forms.PrintDialog]::new()
            $resources.Add($dialog)
            $dialog.Document = $document
            $dialog.AllowSelection = $selection
            $dialog.AllowSomePages = $true
            $dialog.UseEXDialog = $true
            $printer.MinimumPage = 1
            $printer.MaximumPage = 65535
            $printer.FromPage = $printer.ToPage = 1
            if ($dialog.ShowDialog() -ne [Windows.Forms.DialogResult]::OK) {
                [Console]::WriteLine('cancel')
                return
            }
            $printer = $document.PrinterSettings
        }
        if (-not $printer.IsValid) { throw 'Choose a valid printer.' }
        $settings = $document.DefaultPageSettings
        $area = $settings.PrintableArea
        $x = [Math]::Max([double]$area.X, $job.margins[0] * 100.0 / 25.4)
        $y = [Math]::Max([double]$area.Y, $job.margins[2] * 100.0 / 25.4)
        $right = [Math]::Min([double]$area.Right, $settings.Bounds.Width - $job.margins[1] * 100.0 / 25.4)
        $bottom = [Math]::Min([double]$area.Bottom, $settings.Bounds.Height - $job.margins[3] * 100.0 / 25.4)
        $originX = ($x - $settings.HardMarginX) * 0.72
        $originY = ($y - $settings.HardMarginY) * 0.72
        $paper = @{
            width = ($right - $x) * 0.72
            height = ($bottom - $y) * 0.72
            selection = $printer.PrintRange -eq [Drawing.Printing.PrintRange]::Selection
        }
    }
    [Console]::WriteLine(($paper | ConvertTo-Json -Compress))
    $payload = [Console]::ReadLine()
    if (!$payload) { return }
    $layout = $payload | ConvertFrom-Json
    $body = New-PrintFont $job
    $resources.Add($body)
    $header = New-PrintFont $job.header
    $resources.Add($header)
    $footer = New-PrintFont $job.footer
    $resources.Add($footer)
    $foreground = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(-16777216 -bor $job.foreground))
    $resources.Add($foreground)
    $background = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(-16777216 -bor $job.background))
    $resources.Add($background)
    $format = [Drawing.StringFormat]::GenericTypographic
    $resources.Add($format)
    $format.FormatFlags = [Drawing.StringFormatFlags]::NoWrap
    $format.Trimming = [Drawing.StringTrimming]::EllipsisCharacter
    if ($preview) {
        $bitmap = [Drawing.Bitmap]::new(720, 960)
        $resources.Add($bitmap)
        foreach ($page in $layout.pages) {
            $surface = [Drawing.Graphics]::FromImage($bitmap)
            try { Write-PrintPage $surface $page } finally { $surface.Dispose() }
        }
    } else {
        $script:pageIndex = 0
        $limit = $layout.pages.Count
        if ($printer.PrintRange -eq [Drawing.Printing.PrintRange]::SomePages) {
            $script:pageIndex = $printer.FromPage - 1
            $limit = [Math]::Min([int]$limit, $printer.ToPage)
            if ($script:pageIndex -ge $limit) { throw 'Page range is outside this document.' }
        }
        $document.PrintController = [Drawing.Printing.StandardPrintController]::new()
        $document.add_PrintPage({
            param($sender, $eventArgs)
            Write-PrintPage $eventArgs.Graphics $layout.pages[$script:pageIndex]
            $script:pageIndex++
            $eventArgs.HasMorePages = $script:pageIndex -lt $limit
        })
        $document.Print()
    }
    [Console]::WriteLine('done')
} finally {
    for ($i = $resources.Count - 1; $i -ge 0; $i--) { $resources[$i].Dispose() }
}
