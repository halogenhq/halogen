<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Subscriber;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Subscriber> */
final class SubscriberResource extends Resource
{
    protected string $model = Subscriber::class;

    public function recordTitle(Columns $subscriber): Column
    {
        return $subscriber->email;
    }

    public function tenantOwnershipRelationship(Columns $subscriber): Relation
    {
        return $subscriber->publication;
    }

    public function form(Columns $subscriber): Form
    {
        return Form::make([
            TextInput::make($subscriber->email)->required()->maxLength(255),
            TextInput::make($subscriber->first_name)->required()->maxLength(100),
            TextInput::make($subscriber->last_name)->maxLength(100),
        ]);
    }

    public function table(Columns $subscriber): Table
    {
        return Table::make([
            TextColumn::make($subscriber->email),
            TextColumn::make($subscriber->first_name),
            TextColumn::make($subscriber->last_name),
            TextColumn::make($subscriber->status),
            TextColumn::make($subscriber->created_at),
        ]);
    }
}
