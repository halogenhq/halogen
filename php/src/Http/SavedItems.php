<?php

declare(strict_types=1);

namespace Halogen\Http;

/**
 * The items of a list before and after a save that changed one. An item that is on both sides is the same object.
 *
 * @internal
 */
final readonly class SavedItems
{
    /**
     * @param  list<SavedItem>  $old  In the form's order, as are the new ones.
     * @param  list<SavedItem>  $new
     */
    public function __construct(public array $old, public array $new) {}

    public static function of(SavedItem $item): self
    {
        return new self($item->before === null ? [] : [$item], $item->after === null ? [] : [$item]);
    }
}
