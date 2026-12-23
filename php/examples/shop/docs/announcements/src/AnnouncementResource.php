<?php

declare(strict_types=1);

namespace Acme\Announcements;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Announcement> */
final class AnnouncementResource extends Resource
{
    protected string $model = Announcement::class;

    public function form(Columns $announcement): Form
    {
        return Form::make([TextInput::make($announcement->title)->required()->maxLength(255)]);
    }

    public function table(Columns $announcement): Table
    {
        return Table::make([TextColumn::make($announcement->title)->searchable()]);
    }
}
