<?php

declare(strict_types=1);

namespace Halogen\Form;

/**
 * The fields of a form, or of one item of its lists, as the browser holds them.
 *
 * @internal
 */
final readonly class FormLevel
{
    /**
     * @param  array<string, Field>  $fields  Those that the user sees.
     * @param  array<string, mixed>  $values
     * @param  string  $path  Where the item's values are, as in `speakers.0.`, or nothing for the form's own.
     * @param  class-string|null  $item  What the item's fields name their columns of.
     * @param  FormLevel|null  $around  The form or the item that holds the related record of these fields, which its hooks have too.
     * @param  bool  $isOpen  Whether a hook may set the fields: the user may change each list that holds the item.
     */
    public function __construct(public array $fields, public array $values, public string $path = '', public ?string $item = null, public ?self $around = null, public bool $isOpen = true) {}
}
