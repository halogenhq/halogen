<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * @internal
 *
 * @template TRelated of Model
 */
trait OffersRecords
{
    private OptionSettings $settings;

    /**
     * Narrows the related records that the user reaches, for the options and for what a write takes.
     *
     * @param  Closure(Builder<TRelated>): Builder<TRelated>  $query
     */
    public function queryUsing(Closure $query): static
    {
        $this->settings('queryUsing')->query = $query;

        return $this;
    }

    /**
     * Searches these columns of the related model in place of the title.
     *
     * @param  Column<TRelated, mixed>|RelatedColumn<*, mixed>  ...$columns
     */
    public function searchableColumns(Column|RelatedColumn ...$columns): static
    {
        $settings = $this->settings('searchableColumns');
        $settings->searched = [...$settings->searched, ...array_values($columns)];

        return $this;
    }

    /** @param Closure(TRelated): string $label */
    public function optionLabelUsing(Closure $label): static
    {
        $this->settings('optionLabelUsing')->label = $label;

        return $this;
    }

    /**
     * Shows a line under each option's label. `null` shows none.
     *
     * @param  Closure(TRelated): (string|null)  $description
     */
    public function optionDescriptionUsing(Closure $description): static
    {
        $this->settings('optionDescriptionUsing')->description = $description;

        return $this;
    }

    /**
     * Shows an image before each option's label, by its URL. `null` shows none.
     *
     * @param  Closure(TRelated): (string|null)  $image
     */
    public function optionImageUsing(Closure $image): static
    {
        $this->settings('optionImageUsing')->image = $image;

        return $this;
    }

    /** How many related records load at a time, which are 50 unless set. */
    public function optionsLimit(int $limit): static
    {
        $this->settings('optionsLimit')->limit = $limit;

        return $this;
    }

    /** Creates a related record through its resource's form, under its policy. */
    public function createOptionForm(): static
    {
        $this->settings('createOptionForm')->createsOption = true;

        return $this;
    }

    /**
     * Creates a related record through a form of some of its resource's fields.
     *
     * @param  Closure(Columns<TRelated>): Form  $form
     */
    public function createOptionFormUsing(Closure $form): static
    {
        $settings = $this->settings('createOptionFormUsing');
        [$settings->createsOption, $settings->createForm] = [true, $form];

        return $this;
    }

    /** Edits the chosen record through its resource's form, under its policy. */
    public function editOptionForm(): static
    {
        $this->settings('editOptionForm')->editsOption = true;

        return $this;
    }

    /** Chooses from the related resource's table too. */
    public function tableSelect(): static
    {
        $this->settings('tableSelect')->opensTable = true;

        return $this;
    }

    private function settings(?string $setter = null): OptionSettings
    {
        $settings = $this->settings ??= new OptionSettings;
        if ($setter !== null) {
            $settings->called[$setter] = true;
        }

        return $settings;
    }
}
