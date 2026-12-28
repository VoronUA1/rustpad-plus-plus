param(
    [Parameter(Mandatory)][string]$ReferenceDirectory,
    [Parameter(Mandatory)][string]$CaptureDirectory,
    [int]$FirstScreenshot = 206
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
if (-not ('Rustpad.DialogComparison' -as [type])) {
    Add-Type -TypeDefinition @"
namespace Rustpad {
    public static class DialogComparison {
        static double Luminance(byte[] pixels, int offset) {
            return 0.114 * pixels[offset] + 0.587 * pixels[offset + 1] + 0.299 * pixels[offset + 2];
        }

        static double Block(byte[] a, byte[] b, int origin, int stride) {
            double x = 0, y = 0, xx = 0, yy = 0, xy = 0;
            for (int row = 0; row < 8; row++) {
                for (int col = 0; col < 8; col++) {
                    int index = origin + row * stride + col * 4;
                    double u = Luminance(a, index), v = Luminance(b, index);
                    x += u;
                    y += v;
                    xx += u * u;
                    yy += v * v;
                    xy += u * v;
                }
            }
            x /= 64;
            y /= 64;
            double covariance = xy / 64 - x * y;
            double variance = xx / 64 - x * x + yy / 64 - y * y;
            return (2 * x * y + 6.5025) * (2 * covariance + 58.5225)
                / ((x * x + y * y + 6.5025) * (variance + 58.5225));
        }

        public static double Compare(byte[] a, byte[] b, int width, int height) {
            double total = 0;
            for (int y = 0; y < height; y += 8) {
                for (int x = 0; x < width; x += 8) {
                    total += Block(a, b, (y * width + x) * 4, width * 4);
                }
            }
            return total * 64 / (width * height);
        }
    }
}
"@
}

function Read-DialogPixels([string]$Path, [Drawing.Rectangle]$Bounds, [int]$Width, [int]$Height) {
    $image = [Drawing.Bitmap]::FromFile((Resolve-Path -LiteralPath $Path).Path)
    try {
        if ($image.Width -lt $Bounds.Right -or $image.Height -lt $Bounds.Bottom) {
            throw "Image too small for dialog bounds in $Path"
        }
        $canvas = [Drawing.Bitmap]::new($Width, $Height)
        try {
            $box = [Drawing.Rectangle]::new(0, 0, $Width, $Height)
            $graphics = [Drawing.Graphics]::FromImage($canvas)
            try {
                $graphics.InterpolationMode = 'HighQualityBicubic'
                $graphics.DrawImage($image, $box, $Bounds, [Drawing.GraphicsUnit]::Pixel)
            } finally {
                $graphics.Dispose()
            }
            $data = $canvas.LockBits($box, 'ReadOnly', 'Format32bppArgb')
            try {
                $pixels = [byte[]]::new($Width * $Height * 4)
                [Runtime.InteropServices.Marshal]::Copy($data.Scan0, $pixels, 0, $pixels.Length)
                return ,$pixels
            } finally {
                $canvas.UnlockBits($data)
            }
        } finally {
            $canvas.Dispose()
        }
    } finally {
        $image.Dispose()
    }
}

$pages = Get-Content -LiteralPath "$PSScriptRoot/../locales/preferences.json" -Raw | ConvertFrom-Json
foreach ($index in 0..26) {
    $number = $FirstScreenshot + $index
    if ($index -lt 24) {
        $name = "page-$index"
        $title = $pages[$index].title
        $reference = [Drawing.Rectangle]::new(308, 231, 1305, 601)
        $actual = [Drawing.Rectangle]::new(102, 164, 1566, 721)
        $width = 1040
        $height = 480
    } else {
        $name = @('style', 'bespin', 'languages')[$index - 24]
        $title = @('Global override', 'Bespin default style', 'Language list')[$index - 24]
        $reference = [Drawing.Rectangle]::new(398, 218, 1125, 627)
        $actual = [Drawing.Rectangle]::new(210, 148, 1350, 753)
        $width = 896
        $height = 504
    }
    $a = Read-DialogPixels "$ReferenceDirectory/Screenshot ($number).png" $reference $width $height
    $b = Read-DialogPixels "$CaptureDirectory/$name.png" $actual $width $height
    [pscustomobject]@{
        Screenshot = $number
        Dialog = $title
        Image = $name
        SSIM = [Rustpad.DialogComparison]::Compare($a, $b, $width, $height)
    }
}
