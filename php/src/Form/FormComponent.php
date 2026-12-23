<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\BuiltinComponent;

/**
 * What stands in a form over several fields.
 *
 * @internal
 */
interface FormComponent
{
    /** @return non-empty-list<Field> */
    public function fields(): array;

    public function toSchema(): BuiltinComponent;
}
