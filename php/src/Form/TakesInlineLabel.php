<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;

/** @internal */
trait TakesInlineLabel
{
    private true|Absent $inlineLabel = Absent::Property;

    /** Puts each label beside its field. */
    public function inlineLabel(): static
    {
        $this->inlineLabel = true;

        return $this;
    }
}
