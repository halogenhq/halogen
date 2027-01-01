<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Closure;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/** What `PrintLabels` puts on the label of a record, and the papers that it offers. */
final class Labels
{
    /** @var (Closure(Model): ?string)|null */
    private ?Closure $text = null;

    /** @var (Closure(Model): int)|null */
    private ?Closure $copies = null;

    /** @var non-empty-list<LabelSize> */
    private array $sizes;

    private function __construct(private readonly Barcode $barcode)
    {
        $this->sizes = [LabelSize::averyL7160(), LabelSize::avery5160()];
    }

    public static function make(Barcode $barcode): self
    {
        return new self($barcode);
    }

    /**
     * What stands above the code, such as the product's name.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): ?string  $text
     */
    public function textUsing(Closure $text): self
    {
        /** @var Closure(Model): ?string $text */
        $this->text = $text;

        return $this;
    }

    /**
     * How many labels a record needs, such as one for each unit in stock. The page then offers one of each too.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): int  $copies
     */
    public function copiesUsing(Closure $copies): self
    {
        /** @var Closure(Model): int $copies */
        $this->copies = $copies;

        return $this;
    }

    /** @param list<LabelSize> $sizes The papers to choose from, the first one at the start. Avery L7160 and 5160, unless set. */
    public function sizes(array $sizes): self
    {
        $this->sizes = $sizes === [] ? throw new LogicException('Labels::sizes(): name a size at least.') : $sizes;

        return $this;
    }

    /**
     * @internal What the page shows. A record without a code that fits its format has no label.
     *
     * @param  iterable<Model>  $records
     * @return array{format: string, hasText: bool, labels: list<array{code: string, text: ?string, quantity: int}>, hasQuantities: bool, skipped: int, sizes: list<array<string, float|int|string>>}
     */
    public function of(iterable $records): array
    {
        [$labels, $skipped] = [[], 0];
        foreach ($records as $record) {
            $code = $this->barcode->codeOf($record);
            if ($code === null || $this->barcode->format->problem($code) !== null) {
                $skipped++;

                continue;
            }
            $text = $this->text === null ? null : trim((string) ($this->text)($record));
            $labels[] = ['code' => $code, 'text' => $text === '' ? null : $text, 'quantity' => $this->copies === null ? 1 : max(($this->copies)($record), 0)];
        }

        return [
            'format' => $this->barcode->format->value,
            'hasText' => $this->barcode->hasText,
            'labels' => $labels,
            'hasQuantities' => $this->copies !== null,
            'skipped' => $skipped,
            'sizes' => array_map(fn (LabelSize $size): array => $size->toArray(), $this->sizes),
        ];
    }
}
