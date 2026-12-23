<?php

declare(strict_types=1);

namespace Halogen\Appearance;

/**
 * A CSS color as OKLCH, which the shades of a palette move in. The hue is in radians.
 *
 * @internal
 */
final readonly class CssColor
{
    private const array NAMES = [
        'aliceblue' => 'f0f8ff', 'antiquewhite' => 'faebd7', 'aqua' => '00ffff', 'aquamarine' => '7fffd4', 'azure' => 'f0ffff', 'beige' => 'f5f5dc', 'bisque' => 'ffe4c4', 'black' => '000000', 'blanchedalmond' => 'ffebcd', 'blue' => '0000ff', 'blueviolet' => '8a2be2', 'brown' => 'a52a2a', 'burlywood' => 'deb887', 'cadetblue' => '5f9ea0', 'chartreuse' => '7fff00', 'chocolate' => 'd2691e', 'coral' => 'ff7f50', 'cornflowerblue' => '6495ed', 'cornsilk' => 'fff8dc', 'crimson' => 'dc143c', 'cyan' => '00ffff', 'darkblue' => '00008b', 'darkcyan' => '008b8b', 'darkgoldenrod' => 'b8860b', 'darkgray' => 'a9a9a9', 'darkgreen' => '006400', 'darkgrey' => 'a9a9a9', 'darkkhaki' => 'bdb76b', 'darkmagenta' => '8b008b', 'darkolivegreen' => '556b2f', 'darkorange' => 'ff8c00', 'darkorchid' => '9932cc', 'darkred' => '8b0000', 'darksalmon' => 'e9967a', 'darkseagreen' => '8fbc8f', 'darkslateblue' => '483d8b', 'darkslategray' => '2f4f4f', 'darkslategrey' => '2f4f4f', 'darkturquoise' => '00ced1', 'darkviolet' => '9400d3', 'deeppink' => 'ff1493', 'deepskyblue' => '00bfff', 'dimgray' => '696969', 'dimgrey' => '696969', 'dodgerblue' => '1e90ff', 'firebrick' => 'b22222', 'floralwhite' => 'fffaf0', 'forestgreen' => '228b22', 'fuchsia' => 'ff00ff', 'gainsboro' => 'dcdcdc', 'ghostwhite' => 'f8f8ff', 'gold' => 'ffd700', 'goldenrod' => 'daa520', 'gray' => '808080', 'green' => '008000', 'greenyellow' => 'adff2f', 'grey' => '808080', 'honeydew' => 'f0fff0', 'hotpink' => 'ff69b4', 'indianred' => 'cd5c5c', 'indigo' => '4b0082', 'ivory' => 'fffff0', 'khaki' => 'f0e68c', 'lavender' => 'e6e6fa', 'lavenderblush' => 'fff0f5', 'lawngreen' => '7cfc00', 'lemonchiffon' => 'fffacd', 'lightblue' => 'add8e6', 'lightcoral' => 'f08080', 'lightcyan' => 'e0ffff', 'lightgoldenrodyellow' => 'fafad2', 'lightgray' => 'd3d3d3', 'lightgreen' => '90ee90', 'lightgrey' => 'd3d3d3', 'lightpink' => 'ffb6c1', 'lightsalmon' => 'ffa07a', 'lightseagreen' => '20b2aa', 'lightskyblue' => '87cefa', 'lightslategray' => '778899', 'lightslategrey' => '778899', 'lightsteelblue' => 'b0c4de', 'lightyellow' => 'ffffe0', 'lime' => '00ff00', 'limegreen' => '32cd32', 'linen' => 'faf0e6', 'magenta' => 'ff00ff', 'maroon' => '800000', 'mediumaquamarine' => '66cdaa', 'mediumblue' => '0000cd', 'mediumorchid' => 'ba55d3', 'mediumpurple' => '9370db', 'mediumseagreen' => '3cb371', 'mediumslateblue' => '7b68ee', 'mediumspringgreen' => '00fa9a', 'mediumturquoise' => '48d1cc', 'mediumvioletred' => 'c71585', 'midnightblue' => '191970', 'mintcream' => 'f5fffa', 'mistyrose' => 'ffe4e1', 'moccasin' => 'ffe4b5', 'navajowhite' => 'ffdead', 'navy' => '000080', 'oldlace' => 'fdf5e6', 'olive' => '808000', 'olivedrab' => '6b8e23', 'orange' => 'ffa500', 'orangered' => 'ff4500', 'orchid' => 'da70d6', 'palegoldenrod' => 'eee8aa', 'palegreen' => '98fb98', 'paleturquoise' => 'afeeee', 'palevioletred' => 'db7093', 'papayawhip' => 'ffefd5', 'peachpuff' => 'ffdab9', 'peru' => 'cd853f', 'pink' => 'ffc0cb', 'plum' => 'dda0dd', 'powderblue' => 'b0e0e6', 'purple' => '800080', 'rebeccapurple' => '663399', 'red' => 'ff0000', 'rosybrown' => 'bc8f8f', 'royalblue' => '4169e1', 'saddlebrown' => '8b4513', 'salmon' => 'fa8072', 'sandybrown' => 'f4a460', 'seagreen' => '2e8b57', 'seashell' => 'fff5ee', 'sienna' => 'a0522d', 'silver' => 'c0c0c0', 'skyblue' => '87ceeb', 'slateblue' => '6a5acd', 'slategray' => '708090', 'slategrey' => '708090', 'snow' => 'fffafa', 'springgreen' => '00ff7f', 'steelblue' => '4682b4', 'tan' => 'd2b48c', 'teal' => '008080', 'thistle' => 'd8bfd8', 'tomato' => 'ff6347', 'turquoise' => '40e0d0', 'violet' => 'ee82ee', 'wheat' => 'f5deb3', 'white' => 'ffffff', 'whitesmoke' => 'f5f5f5', 'yellow' => 'ffff00', 'yellowgreen' => '9acd32',
    ];

    public function __construct(public float $lightness, public float $chroma, public float $hue, public float $alpha = 1.0) {}

    /** Null where the text is no opaque color in hex, by name, or of `rgb()`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()` or `oklch()`. */
    public static function parse(string $color): ?self
    {
        $read = self::read($color);

        return $read?->alpha === 1.0 ? $read : null;
    }

    /** One that may be transparent too. */
    public static function read(string $color): ?self
    {
        $color = strtolower(trim($color));
        $hex = $color === 'transparent' ? '00000000' : self::NAMES[$color] ?? (str_starts_with($color, '#') ? substr($color, 1) : '');
        if (preg_match('/^(?:[0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/D', $hex) === 1) {
            $hex = strlen($hex) < 6 ? (string) preg_replace('/./', '$0$0', $hex) : $hex;

            return self::ofRgb(array_map(fn (string $channel): float => (float) hexdec($channel) / 255, str_split(substr($hex, 0, 6), 2)))
                ->fade(strlen($hex) === 8 ? hexdec(substr($hex, 6)) / 255 : 1.0);
        }
        if (preg_match('/^(rgb|hsl|hwb|lab|lch|oklab|oklch)(?:(?<=rgb|hsl|hwb)a)?\(([^()]+)\)$/D', $color, $found) !== 1) {
            return null;
        }
        $values = preg_split('~\s*[,/]\s*|\s+~', trim($found[2])) ?: [];
        $alpha = self::number($values[3] ?? '1', 1);
        if (! in_array(count($values), [3, 4], true) || $alpha === null) {
            return null;
        }
        // What `100%` stands for in each place.
        $whole = ['rgb' => [255, 255, 255], 'hsl' => [360, 100, 100], 'hwb' => [360, 100, 100], 'lab' => [100, 125, 125], 'lch' => [100, 150, 360], 'oklab' => [1, 0.4, 0.4], 'oklch' => [1, 0.4, 360]][$found[1]];
        $numbers = array_map(self::number(...), array_slice($values, 0, 3), $whole);
        if (in_array(null, $numbers, true)) {
            return null;
        }
        [$a, $b, $c] = $numbers;

        return (match ($found[1]) {
            'rgb' => self::ofRgb([$a / 255, $b / 255, $c / 255]),
            'hsl' => self::ofHsl($a, $b / 100, $c / 100),
            'hwb' => self::ofHwb($a, $b / 100, $c / 100),
            'lab' => self::ofLab($a, $b, $c),
            'lch' => self::ofLab($a, max($b, 0.0) * cos(deg2rad($c)), max($b, 0.0) * sin(deg2rad($c))),
            'oklab' => self::ofOklab($a, $b, $c),
            'oklch' => new self($a, max($b, 0.0), deg2rad($c)),
        })->fade($alpha);
    }

    private function fade(float $alpha): self
    {
        return new self($this->lightness, $this->chroma, $this->hue, min(max($alpha, 0.0), 1.0));
    }

    /**
     * The closest that a screen shows, with less chroma where sRGB has no such color.
     *
     * @return array{int, int, int}
     */
    public function toRgb(): array
    {
        $chroma = $this->chroma;
        if (! self::isShown($this->rgb($chroma))) {
            [$inside, $outside] = [0.0, $chroma];
            for ($step = 0; $step < 24; $step++) {
                $middle = ($inside + $outside) / 2;
                self::isShown($this->rgb($middle)) ? $inside = $middle : $outside = $middle;
            }
            $chroma = $inside;
        }
        [$red, $green, $blue] = array_map(fn (float $channel): int => (int) round(min(max($channel, 0.0), 1.0) * 255), $this->rgb($chroma));

        return [$red, $green, $blue];
    }

    /** @return array{float, float, float} */
    private function rgb(float $chroma): array
    {
        [$a, $b] = [$chroma * cos($this->hue), $chroma * sin($this->hue)];
        $long = ($this->lightness + 0.3963377774 * $a + 0.2158037573 * $b) ** 3;
        $medium = ($this->lightness - 0.1055613458 * $a - 0.0638541728 * $b) ** 3;
        $short = ($this->lightness - 0.0894841775 * $a - 1.2914855480 * $b) ** 3;
        $encode = fn (float $linear): float => $linear >= 0.0031308 ? 1.055 * $linear ** (1 / 2.4) - 0.055 : 12.92 * $linear;

        return [
            $encode(4.0767416621 * $long - 3.3077115913 * $medium + 0.2309699292 * $short),
            $encode(-1.2684380046 * $long + 2.6097574011 * $medium - 0.3413193965 * $short),
            $encode(-0.0041960863 * $long - 0.7034186147 * $medium + 1.7076147010 * $short),
        ];
    }

    /** @param array{float, float, float} $rgb */
    private static function isShown(array $rgb): bool
    {
        return array_all($rgb, fn (float $channel): bool => $channel >= 0 && $channel <= 1);
    }

    /** @param array<float> $rgb */
    private static function ofRgb(array $rgb): self
    {
        [$red, $green, $blue] = array_map(function (float $channel): float {
            $channel = min(max($channel, 0.0), 1.0);

            return $channel <= 0.04045 ? $channel / 12.92 : (($channel + 0.055) / 1.055) ** 2.4;
        }, $rgb);

        return self::ofLinear($red, $green, $blue);
    }

    // Outside sRGB, a channel may be negative or over 1.
    private static function ofLinear(float $red, float $green, float $blue): self
    {
        $root = fn (float $cone): float => $cone < 0 ? -((-$cone) ** (1 / 3)) : $cone ** (1 / 3);
        $long = $root(0.4122214708 * $red + 0.5363325363 * $green + 0.0514459929 * $blue);
        $medium = $root(0.2119034982 * $red + 0.6806995451 * $green + 0.1073969566 * $blue);
        $short = $root(0.0883024619 * $red + 0.2817188376 * $green + 0.6299787005 * $blue);

        return self::ofOklab(
            0.2104542553 * $long + 0.7936177850 * $medium - 0.0040720468 * $short,
            1.9779984951 * $long - 2.4285922050 * $medium + 0.4505937099 * $short,
            0.0259040371 * $long + 0.7827717662 * $medium - 0.8086757660 * $short,
        );
    }

    private static function ofOklab(float $lightness, float $a, float $b): self
    {
        return new self($lightness, sqrt($a ** 2 + $b ** 2), atan2($b, $a));
    }

    // CIE Lab under D50, in which CSS writes `lab()` and `lch()`.
    private static function ofLab(float $lightness, float $a, float $b): self
    {
        $light = (min(max($lightness, 0.0), 100.0) + 16) / 116;
        $linear = fn (float $value): float => $value > 6 / 29 ? $value ** 3 : ($value - 16 / 116) * 3 * (6 / 29) ** 2;
        [$x, $y, $z] = [0.96422 * $linear($light + $a / 500), $linear($light), 0.82521 * $linear($light - $b / 200)];

        return self::ofLinear(
            3.1338561 * $x - 1.6168667 * $y - 0.4906146 * $z,
            -0.9787684 * $x + 1.9161415 * $y + 0.0334540 * $z,
            0.0719453 * $x - 0.2289914 * $y + 1.4052427 * $z,
        );
    }

    private static function ofHsl(float $hue, float $saturation, float $lightness): self
    {
        $reach = $saturation * min($lightness, 1 - $lightness);

        return self::ofRgb(array_map(function (int $offset) use ($hue, $lightness, $reach): float {
            $at = fmod($offset + $hue / 30 + 12_000, 12);

            return $lightness - $reach * max(-1.0, min($at - 3, 9 - $at, 1.0));
        }, [0, 8, 4]));
    }

    private static function ofHwb(float $hue, float $white, float $black): self
    {
        if ($white + $black >= 1) {
            return self::ofRgb(array_fill(0, 3, $white / ($white + $black)));
        }
        $value = 1 - $black;
        $lightness = ($value + $white) / 2;

        return self::ofHsl($hue, ($value - $lightness) / min($lightness, 1 - $lightness), $lightness);
    }

    private static function number(string $value, float $whole): ?float
    {
        if ($value === 'none') {
            return 0.0;
        }
        if (preg_match('/^([+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?)(%|deg)?$/D', $value, $found) !== 1) {
            return null;
        }

        return ($found[2] ?? '') === '%' ? (float) $found[1] / 100 * $whole : (float) $found[1];
    }
}
