<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Kiosk;

use Closure;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\ImageColumn;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Flyer> */
final class FlyerResource extends Resource
{
    /** @var (Closure(string, Flyer): mixed)|null */
    public static ?Closure $hook = null;

    /** @var array{create: bool, edit: bool, view: bool} */
    public static array $pages = ['create' => true, 'edit' => true, 'view' => true];

    protected string $model = Flyer::class;

    protected ?string $recordStore = FlyerStore::class;

    public function form(Columns $flyer): Form
    {
        return Form::make([
            TextInput::make($flyer->name)->required()->maxLength(40),
            TextInput::make($flyer->title)->required(),
            TextInput::make($flyer->copies)->numeric()->required(),
            FileUpload::make($flyer->photo)->image()->disk('local')->directory('flyers'),
        ]);
    }

    public function table(Columns $flyer): Table
    {
        return Table::make([
            ImageColumn::make($flyer->photo)->decorative()->disk('local'),
            TextColumn::make($flyer->name)->sortable(),
            TextInputColumn::make($flyer->title)->searchable(),
            TextColumn::make($flyer->copies)->sortable()->summarize(Sum::make()),
        ])->defaultSort($flyer->name)->paginated([2, 10])
            ->recordActions([Reprint::class, ...(self::$pages['edit'] ? [EditAction::make()] : []), DeleteAction::make()])
            ->toolbarActions([ReprintSelected::class, DeleteBulkAction::make()]);
    }

    public function hasCreatePage(): bool
    {
        return self::$pages['create'];
    }

    public function hasEditPage(): bool
    {
        return self::$pages['edit'];
    }

    public function hasViewPage(): bool
    {
        return self::$pages['view'];
    }

    public function recordTitle(Columns $flyer): Column
    {
        return $flyer->title;
    }

    public function api(Columns $flyer): ApiAccess
    {
        $access = ApiAccess::read()->update()->delete();

        return self::$pages['create'] ? $access->create() : $access;
    }

    public function ai(Columns $flyer): AiAccess
    {
        $access = AiAccess::read()->update()->delete();

        return self::$pages['create'] ? $access->create() : $access;
    }

    public function afterCreate(Model $flyer): void
    {
        self::$hook === null ?: (self::$hook)('afterCreate', $flyer);
    }

    public function beforeSave(Model $flyer): void
    {
        self::$hook === null ?: (self::$hook)('beforeSave', $flyer);
    }

    public function afterSave(Model $flyer): void
    {
        self::$hook === null ?: (self::$hook)('afterSave', $flyer);
    }
}
