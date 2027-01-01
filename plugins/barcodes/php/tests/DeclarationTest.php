<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Closure;
use Halogen\Barcodes\Barcode;
use Halogen\Barcodes\Labels;
use Halogen\Barcodes\LabelSize;
use LogicException;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class DeclarationTest extends TestCase
{
    #[DataProvider('refusals')]
    public function test_a_declaration_refuses(Closure $declare, string $problem): void
    {
        $this->expectException(LogicException::class);
        $this->expectExceptionMessage($problem);
        $declare();
    }

    /** @return array<string, array{Closure(): object, string}> */
    public static function refusals(): array
    {
        $code = fn (): Barcode => Barcode::computed(fn (Product $product): string => "P{$product->id}");

        return [
            'an input of a computed code' => [fn () => $code()->input(), 'no column holds a computed code'],
            'labels without a size' => [fn () => Labels::make($code())->sizes([]), 'name a size at least'],
            'a label of no height' => [fn () => LabelSize::roll(62, 0), 'of some size'],
            'a sheet wider than its paper' => [fn () => LabelSize::sheet('Wide', columns: 4, rows: 7, width: 63.5, height: 38.1, top: 15, left: 7), "don't fit on its paper"],
        ];
    }

    public function test_the_sizes_are_in_millimetres(): void
    {
        $this->assertSame(['62 × 29 mm', 62.0, 29.0], array_slice(array_values(LabelSize::roll(62, 29)->toArray()), 0, 3));
        $this->assertSame('Avery L7160', LabelSize::averyL7160()->toArray()['name']);
        $this->assertSame(215.9, LabelSize::avery5160()->toArray()['paperWidth']);
    }
}
