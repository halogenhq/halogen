<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Illuminate\Database\Eloquent\Model;

/**
 * The live value of a form's field, which a condition of another field reads.
 *
 * @param  Column<Model|Input, mixed>  $column
 */
function field(Column $column): FieldValue
{
    return new FieldValue($column->name());
}
