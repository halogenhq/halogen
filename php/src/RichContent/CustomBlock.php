<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Support\Htmlable;

/**
 * A block that a rich editor inserts with a form. Its constructor's values are the ones that the content stores, and a
 * stored block that no longer fits them is dropped.
 */
abstract readonly class CustomBlock implements Input
{
    /** What the content stores as the block's type, unique among an editor's blocks. */
    abstract public static function id(): string;

    abstract public static function label(): string;

    public static function icon(): Icon|CustomIcon|null
    {
        return null;
    }

    /**
     * The form that the user fills in, built for each request. It takes a form's own fields: none that uploads a file,
     * chooses related records or asks for an ability.
     *
     * @param  Columns<static>  $block
     */
    abstract public static function form(Columns $block): Form;

    /** The block's HTML, which the page trusts. Return a view, which escapes what the block holds. */
    abstract public function render(): Htmlable;

    /** What the editor shows of the block. */
    public function preview(): Htmlable
    {
        return $this->render();
    }

    /**
     * What the content stores of the block.
     *
     * @internal
     *
     * @return array<string, mixed>
     */
    final public function config(): array
    {
        return InputClass::values($this);
    }
}
