<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Model;

/** A record's action that another action's modal offers, such as "Schedule instead" in the modal of Publish. */
interface FooterAction
{
    /** What the modal starts from, given the validated input of the one that offers it. */
    public function fillFrom(Model $record, Input $parent): Input;
}
