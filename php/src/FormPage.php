<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Input;

/**
 * A page whose form the user saves, such as the settings.
 *
 * `submit()` runs in a transaction, on what `mount()` gave with what the user changed. The toast says that it's saved, unless
 * this returns another. A page may add `redirectUrl(TData $data): ?string`, which says where a save leads, such as to the
 * tenant that it opened. Both name the page's own data class.
 *
 * @template TData of Input
 *
 * @extends Page<TData>
 *
 * @method Notification|null submit(TData $data)
 */
abstract class FormPage extends Page
{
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
}
