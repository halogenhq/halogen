<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\Role;
use App\Models\User;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;

/** @extends \Halogen\Resource<User> */
final class StaffResource extends Resource
{
    protected string $model = User::class;

    public function slug(): string
    {
        return 'staff';
    }

    public function modelLabel(): string
    {
        return __('staff member');
    }

    public function pluralModelLabel(): string
    {
        return __('staff');
    }

    public function navigationLabel(): string
    {
        return __('Staff');
    }

    /** A writer finds their own record alone. */
    public function query(Builder $query): Builder
    {
        $user = Auth::user();

        return match (true) {
            ! $user instanceof User => $query->whereRaw('1 = 0'),
            $user->role->isWriter() => $query->whereKey($user->id),
            default => $query,
        };
    }

    public function recordTitle(Columns $user): Column
    {
        return $user->name;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function form(Columns $user): Form
    {
        return Form::make([
            TextInput::make($user->name)->required()->maxLength(255),
            TextInput::make($user->email)->email()->required()->unique(),
            Textarea::make($user->bio)->rows(3)->nullable()->maxLength(500)->hiddenOn(Operation::Create)->columnSpanFull(),
        ]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([
            TextColumn::make($user->name)->sortable()->searchable(),
            TextColumn::make($user->email)->sortable()->searchable()->toggleable(),
            TextColumn::make($user->role)->badge()->labels(Role::options()),
        ])->filters([
            TernaryFilter::nullable($user->email_verified_at)->name('verified')->label(__('Email verified')),
        ]);
    }

    /** Nobody knows the password of a new colleague, who sets their own. */
    public function mutateBeforeCreate(array $attributes): array
    {
        return [...$attributes, 'role' => Role::Author, 'password' => Str::random(40)];
    }

    /** The colleague works on the title that the admin adds them from. */
    public function afterCreate(Model $user): void
    {
        $user->publications()->attach(app(CurrentTenant::class)->get());
    }

    public function beforeDelete(Model $user): void
    {
        $posts = $user->posts()->count();
        abort_if($posts > 0, 409, __(':name still writes :count posts. Hand them over before deleting them.', ['name' => $user->name, 'count' => $posts]));
    }
}
