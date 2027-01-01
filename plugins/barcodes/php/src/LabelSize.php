<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use LogicException;

/** A sheet of labels, or a roll, in millimetres. */
final readonly class LabelSize
{
    private function __construct(
        private string $name,
        private float $paperWidth,
        private float $paperHeight,
        private int $columns,
        private int $rows,
        private float $width,
        private float $height,
        private float $top,
        private float $left,
        private float $columnGap,
        private float $rowGap,
    ) {
        if (min($width, $height, $paperWidth, $paperHeight) <= 0 || min($columns, $rows) < 1 || min($top, $left, $columnGap, $rowGap) < 0) {
            throw new LogicException("LabelSize: [{$name}] needs a label and a paper of some size, a column and a row, and no negative distance.");
        }
        // A tenth of a millimetre for the rounding of a template's inches.
        if ($left + $columns * $width + ($columns - 1) * $columnGap > $paperWidth + 0.1 || $top + $rows * $height + ($rows - 1) * $rowGap > $paperHeight + 0.1) {
            throw new LogicException("LabelSize: the labels of [{$name}] don't fit on its paper of {$paperWidth} by {$paperHeight} mm.");
        }
    }

    /** 21 labels of 63.5 by 38.1 mm on A4. */
    public static function averyL7160(): self
    {
        return self::sheet('Avery L7160', columns: 3, rows: 7, width: 63.5, height: 38.1, top: 15.15, left: 7.21, columnGap: 2.54);
    }

    /** 30 labels of 2⅝ by 1 inch on US Letter. */
    public static function avery5160(): self
    {
        return self::sheet('Avery 5160', columns: 3, rows: 10, width: 66.8, height: 25.4, top: 12.7, left: 4.76, columnGap: 3.05, paperWidth: 215.9, paperHeight: 279.4);
    }

    /**
     * A sheet of your own, on A4 unless set.
     *
     * @param  string  $name  What the user chooses it by.
     * @param  float  $top  From the top of the paper to the first label.
     * @param  float  $left  From the left of the paper to the first label.
     * @param  float  $columnGap  Between two labels side by side.
     * @param  float  $rowGap  Between two labels one under the other.
     */
    public static function sheet(string $name, int $columns, int $rows, float $width, float $height, float $top, float $left, float $columnGap = 0, float $rowGap = 0, float $paperWidth = 210, float $paperHeight = 297): self
    {
        return new self($name, $paperWidth, $paperHeight, $columns, $rows, $width, $height, $top, $left, $columnGap, $rowGap);
    }

    /** A roll of labels, of which each is a page. */
    public static function roll(float $width, float $height): self
    {
        return new self("{$width} × {$height} mm", $width, $height, 1, 1, $width, $height, 0, 0, 0, 0);
    }

    /** @return array<string, float|int|string> */
    public function toArray(): array
    {
        return get_object_vars($this);
    }
}
