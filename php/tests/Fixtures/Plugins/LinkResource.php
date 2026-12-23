<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Plugins;

use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;

/** @extends \Halogen\Resource<User> */
final class LinkResource extends Resource
{
    /** @var array<string, mixed> */
    public static array $props = [];

    /** @var (Closure(Columns<User>): Table)|null */
    public static ?Closure $table = null;

    protected string $model = User::class;

    public function form(Columns $user): Form
    {
        return Form::make([CustomField::make($user->name, 'LinkField')->required()->props(self::$props)]);
    }

    public function table(Columns $user): Table
    {
        return self::$table === null ? Table::make([TextColumn::make($user->name)]) : (self::$table)($user);
    }
}
