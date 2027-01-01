<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\ChangeRole;
use App\Admin\Actions\DownloadAllFeeStatements;
use App\Admin\Actions\DownloadFeeStatement;
use App\Admin\Actions\DownloadFeeStatements;
use App\Admin\Actions\EmailFeeStatement;
use App\Admin\Actions\OpenFeeStatement;
use App\Admin\Actions\OpenFeeStatements;
use App\Admin\Actions\RegenerateApiToken;
use App\Admin\Actions\RemakeFeeStatement;
use App\Admin\Actions\ResetMultiFactorAuthentication;
use App\Admin\Pages\AccessPage;
use App\Admin\Pages\ContactDetailsPage;
use App\Admin\RelationManagers\StaffBeats;
use App\Admin\RelationManagers\StaffPosts;
use App\Admin\RelationManagers\StaffReviews;
use App\Enums\Role;
use App\Models\User;
use App\Notifications\Invitation;
use DateTimeZone;
use Halogen\Action\ActionGroup;
use Halogen\Action\ClientAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ImpersonateAction;
use Halogen\Action\SaveSectionAction;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\ActivityLog\ActivityLog;
use Halogen\Ai\AiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Files\FileVisibility;
use Halogen\Form\CheckboxList;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Table\ImageColumn;
use Halogen\Table\Lens;
use Halogen\Table\SelectFilter;
use Halogen\Table\Sort;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/** @extends \Halogen\Resource<User> */
#[Navigation(icon: Icon::Users, group: Desk::Administration, sort: 1)]
#[Slug('staff')]
final class StaffResource extends Resource
{
    protected string $model = User::class;

    private const string NEWSROOM = 'Asia/Ho_Chi_Minh';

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

    public function isRestorable(): bool
    {
        return true;
    }

    public function ai(Columns $user): AiAccess
    {
        return AiAccess::read()->withoutFields([$user->api_token]);
    }

    public function globalSearch(Columns $user): GlobalSearch
    {
        return GlobalSearch::make([$user->name, $user->email]);
    }

    public function form(Columns $user): Form
    {
        return Form::make([
            Tabs::make([
                Tab::make(__('Profile'))->key('profile')->icon(Icon::User)->schema([
                    TextInput::make($user->name)->required()->maxLength(255),
                    TextInput::make($user->email)->email()->required()->maxLength(255)->unique()->liveValidation(),
                    Select::enum($user->role)->required()->default(Role::Author)->editableFor('assignRole')->disabledOn(Operation::Edit),
                    Textarea::make($user->bio)->rows(3)->nullable()->maxLength(500)->hiddenOn(Operation::Create),
                    Select::timeZone($user->timezone)
                        ->label(__('Time zone'))
                        ->nullable()
                        ->placeholder(__("Hanoi, the newsroom's"))
                        ->hiddenOn(Operation::Create),
                    // A round portrait, which the staff page and the website crop alike. The website shows it, so its URL is public.
                    FileUpload::make($user->avatar)
                        ->avatar()
                        ->circleCropper()
                        ->disk('public')
                        ->directory('avatars')
                        ->visibility(FileVisibility::Public)
                        ->maxSize(1_024)
                        ->hiddenOn(Operation::Create),
                    // Only the profile tells when the email was verified.
                    TextEntry::make($user->email_verified_at)->label(__('Email verified'))->placeholder(__('Not verified'))->dateTime()->visibleOn(Operation::View),
                ]),
                // An invited colleague sets their own password.
                Tab::make(__('Security'))->key('security')->icon(Icon::KeyRound)->hiddenOn(Operation::Create)->schema([
                    Section::make(__('Password'))->description(__('Leave it blank to keep the current one'))->schema([
                        TextInput::make($user->password)
                            ->password()
                            ->revealable()
                            ->minLength(8)
                            ->confirmed(),
                        TextInput::make($user->input('password_confirmation'))
                            ->label(__('Confirm password'))
                            ->password(),
                    ])->footerActions([SaveSectionAction::make()]),
                    // Admins rotate a departing writer's token and hand a new colleague theirs.
                    Section::make(__('API access'))->description(__("The magazine's API reads the token"))->icon(Icon::Lock)->visibleFor('manageApiTokens')->schema([
                        TextInput::make($user->api_token)
                            ->label(__('API token'))
                            ->password()
                            ->revealable()
                            ->nullable()
                            ->minLength(32)
                            ->maxLength(255)
                            ->helperText(__('Copy a regenerated token before you save: the form shows it once'))
                            ->suffixAction(RegenerateApiToken::class)
                            ->suffixAction(ClientAction::copy('Copy', $user->api_token)->label(__('Copy'))->icon(Icon::Copy)),
                    ]),
                    Section::make(__('Two-factor authentication'))->description(__('Set up on their own profile'))->icon(Icon::ShieldCheck)->schema([
                        TextEntry::computed('multi_factor_authentication', fn (User $member): string => $member->hasSecondFactor() ? 'on' : 'off')
                            ->label(__('Two-factor'))
                            ->badge()
                            ->labels(['on' => __('Set up'), 'off' => __('Not set up')])
                            ->colors(['on' => Color::Success, 'off' => Color::Warning]),
                    ]),
                ]),
                Tab::make(__('Beats'))->key('beats')->icon(Icon::Folder)->badgeCount($user->categories)->schema([
                    CheckboxList::belongsToMany($user->categories->name)
                        ->label(__('Beats'))
                        ->helperText(__('The sections they cover'))
                        ->searchable()
                        ->columns(2),
                ]),
            ])->vertical(),
        ]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([
            // The name beside it says who.
            ImageColumn::make($user->avatar)->decorative()->disk('public')->circular()->imageSize(32)->defaultUrl('/avatars/default.svg'),
            TextColumn::make($user->name)->sortable()->searchable(),
            TextColumn::make($user->email)->sortable()->searchable()->toggleable(),
            TextColumn::enum($user->role)->badge(),
            TextColumn::count($user->posts)->label(__('Posts'))->numeric(0)->sortable(),
            TextColumn::sum($user->posts->fee)
                ->label(__('Fees'))
                ->money('VND')
                ->headerTooltip(__('What the magazine paid for their posts'))
                ->sortable()
                ->visibleFor('viewFees'),
            TextColumn::avg($user->posts->reading_time)
                ->label(__('Average reading time'))
                ->wrapHeader()
                ->width('9rem')
                ->numeric(1)
                ->suffix(' '.__('min'))
                ->sortable()
                ->toggleable(),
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
        ])->recordActions([ActionGroup::make([ViewAction::make(), EditAction::make(), ChangeRole::class, OpenFeeStatement::class, EmailFeeStatement::class, RemakeFeeStatement::class, DownloadFeeStatement::class, ResetMultiFactorAuthentication::class, ImpersonateAction::make(), DeleteAction::make()])])
            ->toolbarActions([OpenFeeStatements::class, DownloadFeeStatements::class, DeleteBulkAction::make()]);
    }

    public function indexHeaderActions(): array
    {
        return [DownloadAllFeeStatements::class];
    }

    /** What a colleague changed, as the editor-in-chief reads it before their review. */
    public function viewHeaderActions(Columns $user): array
    {
        return [
            UrlAction::make('Activity')
                ->label(__('Activity'))
                ->icon(Icon::Activity)
                ->urlUsing(fn (User $user): string => ActivityLog::url($user))
                ->visibleFor('view-activity'),
        ];
    }

    /** The editors thank the busiest writers of the last 90 days at the newsroom's meeting. */
    public function lenses(Columns $user): array
    {
        return [
            Lens::make('top-writers')
                ->label(__('Top writers'))
                ->icon(Icon::Trophy)
                ->table(fn (): Table => Table::make([
                    ImageColumn::make($user->avatar)->decorative()->disk('public')->circular()->imageSize(32)->defaultUrl('/avatars/default.svg'),
                    TextColumn::make($user->name)->searchable(),
                    TextColumn::enum($user->role)->badge(),
                    TextColumn::count($user->recentPosts)->label(__('Posts in 90 days'))->numeric(0),
                    TextColumn::sum($user->recentPosts->fee)->label(__('Fees in 90 days'))->money('VND')->visibleFor('viewFees'),
                ])->defaultSortBy([Sort::count($user->recentPosts)])->emptyStateHeading(__('No posts in the last 90 days')))
                ->queryUsing(fn (Builder $query) => $query->has('recentPosts')),
        ];
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::page(ContactDetailsPage::class), SubNavigationPage::page(AccessPage::class)];
    }

    public function relationManagers(): array
    {
        return [StaffPosts::class, StaffReviews::class, StaffBeats::class];
    }

    /**
     * @param  array<string>  $zones
     * @return array<string>
     */
    private function zones(array $zones): array
    {
        return array_combine($zones, array_map(fn (string $zone): string => str_replace('_', ' ', $zone), $zones));
    }

    /** As Invite staff on the settings does. */
    public function createRecord(Model $record, array $inputs): User
    {
        return Invitation::send($record);
    }

    public function beforeDelete(Model $user): void
    {
        $posts = $user->posts()->count();
        abort_if($posts > 0, 409, __(':name still writes :count posts. Hand them over before deleting them.', ['name' => $user->name, 'count' => $posts]));
    }
}
