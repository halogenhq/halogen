<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Input;
use Illuminate\Http\Request;

/**
 * A component of the host's asset module.
 *
 * @template-contravariant TFilters of Input = Input
 *
 * @extends Widget<TFilters>
 */
abstract class CustomWidget extends Widget
{
    /** The name that the asset module registers. */
    abstract public function component(): string;

    /**
     * What the component gets as its data.
     *
     * @param  Context<TFilters>  $context
     * @return array<string, mixed>|\JsonSerializable|null
     */
    abstract public function content(Context $context): array|\JsonSerializable|null;

    /** @internal */
    final public function data(Context $context, Request $request): mixed
    {
        return $this->content($context);
    }

    public function isLoadedWhenVisible(): bool
    {
        return false;
    }
}
