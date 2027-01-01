<?php

declare(strict_types=1);

namespace Halogen\EmailTexts\Tests;

use Halogen\EmailTexts\EmailTexts;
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
            Gate::define('viewEmailTexts', fn (Member $user): bool => $user->name !== 'Chi');
            Gate::define('manageEmailTexts', fn (Member $user): bool => $user->name === 'Ada');
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resources([OrderShippedTextResource::class, BrokenTextResource::class])
            ->plugins([EmailTexts::make()->locale('en', 'English')->locale('vi', 'Tiếng Việt')->locale('ja', '日本語')]);
    }
}
