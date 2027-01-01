<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Authorization\PolicyAbility;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Signature\Signatures;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(fn () => Gate::define('open-admin', fn (Member $user): bool => true));
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // As a roles plugin answers: Eve's role holds the ability to clear, and Cleo's lacks it.
            ->authorizeUsing(fn (Member $user, PolicyAbility $ability): ?bool => $ability->name !== 'CarriedPolicy::clear_signature' ? null : match ($user->name) {
                'Cleo' => false,
                'Eve' => true,
                default => null,
            })
            ->localeUsing(fn (): string => app()->getLocale())
            ->timezone('Asia/Ho_Chi_Minh')
            ->impersonation()
            ->activityLog()
            ->accessTokens()
            ->mcp(Mcp::make())
            ->resources([DeliveryResource::class, ParcelResource::class, CrateResource::class])
            ->plugins([Signatures::make()->disk('local')->owner(Delivery::class)->owner(Parcel::class)->owner(Crate::class)]);
    }
}
