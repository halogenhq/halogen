<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Recording> */
final class RecordingResource extends Resource
{
    protected string $model = Recording::class;

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function form(Columns $recording): Form
    {
        return Form::make([Select::relationship($recording->lesson->title)->tableSelect()]);
    }

    public function infolist(Columns $recording): Infolist
    {
        return Infolist::make([TextEntry::relationship($recording->lesson->title)]);
    }

    public function table(Columns $recording): Table
    {
        return Table::make([TextColumn::relationship($recording->lesson->title)])->filters([SelectFilter::relationship($recording->lesson->title)]);
    }
}
