<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\Role;
use App\Models\User;
use DateTimeZone;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\SelectFilter;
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

    private const string NEWSROOM = 'Asia/Ho_Chi_Minh';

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
            TextInput::make($user->email)->email()->required()->unique()->liveValidation(),
            Select::enum($user->role)->required()->default(Role::Author)->editableFor('assignRole')->disabledOn(Operation::Edit),
            Textarea::make($user->bio)->rows(3)->nullable()->maxLength(500)->hiddenOn(Operation::Create)->columnSpanFull(),
            Select::timeZone($user->timezone)
                ->label(__('Time zone'))
                ->nullable()
                ->placeholder(__("Hanoi, the newsroom's"))
                ->helperText(__('The panel shows them times in this zone.'))
                ->hiddenOn(Operation::Create),
            TextInput::make($user->password)
                ->password()
                ->revealable()
                ->minLength(8)
                ->confirmed()
                ->helperText(__('Leave it blank to keep the current one.'))
                ->hiddenOn(Operation::Create),
            TextInput::make($user->input('password_confirmation'))
                ->label(__('Confirm password'))
                ->password()
                ->hiddenOn(Operation::Create),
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
            SelectFilter::query('time_zone')
                ->label(__('Time zone'))
                ->multiple()
                ->searchResultsUsing(fn (string $search): array => $this->zones(array_slice(
                    array_filter(DateTimeZone::listIdentifiers(), fn (string $zone): bool => str_contains(strtolower($zone), str_replace(' ', '_', strtolower($search)))),
                    0,
                    50,
                )))
                ->optionLabelsUsing(fn (array $zones): array => $this->zones(array_intersect($zones, DateTimeZone::listIdentifiers())))
                // Who set no zone reads the panel in the newsroom's.
                ->queryUsing(fn (Builder $query, array $zones) => in_array(self::NEWSROOM, $zones, true)
                    ? $query->whereIn('timezone', $zones)->orWhereNull('timezone')
                    : $query->whereIn('timezone', $zones)),
        ]);
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit()];
    }

    /**
     * @param  array<string>  $zones
     * @return array<string>
     */
    private function zones(array $zones): array
    {
        return array_combine($zones, array_map(fn (string $zone): string => str_replace('_', ' ', $zone), $zones));
    }

    /** Nobody knows the password of a new colleague, who sets their own. */
    public function mutateBeforeCreate(array $attributes): array
    {
        return [...$attributes, 'password' => Str::random(40)];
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
