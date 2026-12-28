<?php

declare(strict_types=1);

namespace Halogen\Http\Pages;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\RecordPage;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
use Illuminate\Database\Eloquent\Model;

/** @internal */
trait HoldsRecord
{
    private ?Model $record = null;

    /** @return RecordPage<Model, Input> */
    public function declared(): RecordPage
    {
        return $this->declared;
    }

    public function withRecord(Model $record): static
    {
        $page = clone $this;
        $page->record = $record;

        return $page;
    }

    public function form(Columns $columns): Form
    {
        return $this->declared->form($columns);
    }

    public function mount(): ?Input
    {
        return $this->record === null ? null : $this->declared->mount($this->record);
    }

    public function ability(): string
    {
        return $this->declared->ability() ?? 'view';
    }

    public function slug(): string
    {
        return $this->declared->slug();
    }

    public function title(): string
    {
        return $this->declared->title();
    }

    public function navigationIcon(): Icon|CustomIcon|null
    {
        return $this->declared->navigationIcon();
    }

    public function heading(?Input $data): ?string
    {
        if ($this->record === null || $data === null || ! method_exists($this->declared, 'heading')) {
            return null;
        }
        /** @var string|null $heading The boot check reads its type. */
        $heading = $this->declared->heading($this->record, $data);

        return $heading;
    }

    public function subheading(): ?string
    {
        return $this->declared->subheading();
    }

    public function headerWidgets(): array
    {
        return $this->declared->headerWidgets();
    }

    public function footerWidgets(): array
    {
        return $this->declared->footerWidgets();
    }

    public function maxContentWidth(): ?Width
    {
        return $this->declared->maxContentWidth();
    }
}
