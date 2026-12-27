<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Talk> */
final class TalkResource extends Resource
{
    protected string $model = Talk::class;

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function form(Columns $talk): Form
    {
        return Form::make([
            TextInput::make($talk->title)->required(),
            Select::relationship($talk->meetup->title)->nullable()->tableSelect()->createOptionForm(),
        ]);
    }

    public function table(Columns $talk): Table
    {
        return Table::make([TextColumn::make($talk->title)]);
    }
}
