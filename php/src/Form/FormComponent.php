<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\BuiltinComponent;

/**
 * What stands in a form beside its fields, and may hold some of them.
 *
 * @internal
 */
interface FormComponent
{
    /** @return list<Field> */
    public function fields(): array;

    /** Shows it and its fields only where the layout around it shows. */
    public function hideWithin(Shown $outer): void;

    /** Null for a user who sees none of it. */
    public function toSchema(ShownForm $form): ?BuiltinComponent;
}
