<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/**
 * A page of one record whose form the user saves, such as a second edit page.
 *
 * @template TModel of Model
 * @template TData of Input
 *
 * @extends RecordPage<TModel, TData>
 */
abstract class RecordFormPage extends RecordPage
{
    /**
     * Writes to the record, whose row the panel holds in a transaction. The toast says that it's saved, unless this returns
     * another.
     *
     * @param  TModel  $record
     * @param  TData  $data  What `mount()` gave, with what the user changed.
     */
    abstract public function submit(Model $record, Input $data): ?Notification;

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
