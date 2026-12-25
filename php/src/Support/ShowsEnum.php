<?php

declare(strict_types=1);

namespace Halogen\Support;

use Halogen\Eloquent\ModelCast;

/**
 * How a column and an entry take the labels, the colors and the icons that an enum gives its cases.
 *
 * @internal
 */
trait ShowsEnum
{
    private bool $isOfEnum = false;

    /** @param ?string $cast What the model casts the column to. */
    private function ofEnum(?string $cast): self
    {
        $this->isOfEnum = true;
        $enum = ModelCast::enum($cast);
        if ($enum !== null) {
            $cases = $enum::cases();
            $this->labels = EnumLabels::of($cases);
            $this->colors = EnumLooks::colors($cases);
            $this->icons = EnumLooks::icons($cases);
        }

        return $this;
    }

    /** @return list<string> */
    private function enumProblems(): array
    {
        return $this->isOfEnum && $this->labels === [] ? ['needs a column that the model casts to a backed enum.'] : [];
    }
}
