<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Input;

/**
 * A page whose form the user saves, such as the settings.
 *
 * @template TData of Input
 *
 * @extends Page<TData>
 */
abstract class FormPage extends Page
{
    /**
     * Runs in a transaction. The toast says that it's saved, unless this returns another.
     *
     * @param  TData  $data  What `mount()` gave, with what the user changed.
     */
    abstract public function submit(Input $data): ?Notification;

    /** The ability that saves the form. A user without it reads the form and why. */
    public function submitAbility(): ?string
    {
        return null;
    }

    public function submitLabel(): ?string
    {
        return null;
    }

    /**
     * The version of what `mount()` gives, such as its row's `updated_at`. A save from another version writes nothing, and
     * the form merges the two. The save reads it in its transaction, so lock the row.
     */
    public function version(): ?string
    {
        return null;
    }

    /**
     * Where a save leads, such as to the tenant that it opened. The page stays open, unless this returns a URL.
     *
     * @param  TData  $data
     */
    public function redirectUrl(Input $data): ?string
    {
        return null;
    }
}
