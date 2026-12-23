<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Table\TableSource;

/**
 * Shows a form over the public properties of a class of the host's, read-only.
 *
 * @template TData of Input
 */
abstract class Page extends PanelPage
{
    /** @var class-string<TData> */
    protected string $data;

    /** @param Columns<TData> $columns */
    abstract public function form(Columns $columns): Form;

    /**
     * What the form starts with. Null starts from its fields' defaults.
     *
     * @return TData|null
     */
    public function mount(): ?Input
    {
        return null;
    }

    /**
     * What gives the rows of the table below the form.
     *
     * @return class-string<TableSource<*>>|null
     */
    public function table(): ?string
    {
        return null;
    }

    public function subheading(): ?string
    {
        return null;
    }

    /** Whether the page has a discussion, which the panel's `discussions()` keeps. Each tenant has its own. */
    public function hasDiscussions(): bool
    {
        return false;
    }

    /** The ability of those who edit and delete the others' messages. Nobody does unless it is set. */
    public function moderateDiscussionAbility(): ?string
    {
        return null;
    }

    /** @return class-string<TData> */
    final public function data(): string
    {
        return $this->data;
    }

    final public function resolveForm(): Form
    {
        return $this->form(new Columns($this->data));
    }
}
