<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\Documents;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::define('viewDocuments', fn (Member $user): bool => $user->name !== 'Cam');
            Gate::define('manageDocuments', fn (Member $user): bool => $user->name === 'Ada');
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->resources([OrderResource::class])
            ->plugins([Documents::make()->documents([Invoice::class, Statement::class])->navigationGroup('Administration')]);
    }
}
