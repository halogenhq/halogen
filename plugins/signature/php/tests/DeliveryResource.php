<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use RuntimeException;

/** @extends \Halogen\Resource<Delivery> */
final class DeliveryResource extends Resource
{
    protected string $model = Delivery::class;

    public function recordTitle(Columns $delivery): Column
    {
        return $delivery->title;
    }

    public function form(Columns $delivery): Form
    {
        return Receipt::form($delivery);
    }

    public function infolist(Columns $delivery): Infolist
    {
        return Infolist::make([Receipt::signature()->entry()]);
    }

    public function table(Columns $delivery): Table
    {
        return Table::make([TextColumn::make($delivery->title), Receipt::signature()->column()])
            ->filters([Receipt::signature()->filter()])
            ->recordActions([EditAction::make(), HandOver::class, ReplicateAction::make(), DeleteAction::make()]);
    }

    public function ai(Columns $delivery): AiAccess
    {
        return AiAccess::read()->create()->update();
    }

    public function afterCreate(Model $record): void
    {
        $this->afterSave($record);
    }

    public function afterSave(Model $record): void
    {
        if ($record->title === 'Doomed') {
            throw new RuntimeException('The save fails late.');
        }
    }
}
