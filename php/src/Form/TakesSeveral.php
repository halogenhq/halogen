<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Http\Catalog;

/** @internal */
trait TakesSeveral
{
    private ?int $minItems = null;

    private ?int $maxItems = null;

    private int $maxItemsForProcessing = 500;

    public function minItems(int $count): static
    {
        $this->minItems = $count;

        return $this;
    }

    public function maxItems(int $count): static
    {
        $this->maxItems = $count;

        return $this;
    }

    /** Refuses a longer list before any other rule reads it. */
    public function maxItemsForProcessing(int $count): static
    {
        $this->maxItemsForProcessing = $count;

        return $this;
    }

    /** @return list<string|Closure> */
    private function listRules(): array
    {
        return [
            'array',
            function (string $attribute, mixed $value, Closure $fail): void {
                if (is_array($value) && count($value) > $this->maxItemsForProcessing) {
                    $fail(Catalog::current()->message('validation.too_many_items', ['max' => $this->maxItemsForProcessing]));
                }
            },
            'list',
            ...($this->minItems === null ? [] : ["min:{$this->minItems}"]),
            ...($this->maxItems === null ? [] : ["max:{$this->maxItems}"]),
        ];
    }
}
