<?php

declare(strict_types=1);

namespace Halogen\Form;

/**
 * A field without a blank value of its own: a column that holds no null always takes one of the field's.
 *
 * @internal
 */
trait NeedsValue
{
    use TakesNull;

    /** @internal */
    public function mayWriteNull(): bool
    {
        return $this->isNullable && parent::mayWriteNull();
    }

    /** @return list<string> */
    private function presence(): array
    {
        return $this->isNullable ? [] : ['required'];
    }
}
