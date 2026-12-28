<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/**
 * A page of one record whose form the user saves, such as a second edit page.
 *
 * `submit()` writes to the record, whose row the panel holds in a transaction. It takes what `mount()` gave with what the user
 * changed. The toast says that it's saved, unless this returns another.
 *
 * @template TModel of Model
 * @template TData of Input
 *
 * @extends RecordPage<TModel, TData>
 *
 * @method Notification|null submit(TModel $record, TData $data)
 */
abstract class RecordFormPage extends RecordPage
{
    /** The ability of the record's policy that saves the form. A user without it reads the form and why. */
    public function submitAbility(): string
    {
        return 'update';
    }

    public function submitLabel(): ?string
    {
        return null;
    }
}
