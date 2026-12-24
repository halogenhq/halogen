<?php

declare(strict_types=1);

namespace Docs\Authorization\Verified;

use App\Models\User;
// #region users-and-access/authorization/4
use Docs\Authorization\Named\ProductResource;
use Halogen\Authorization\PolicyAbility;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->authorizeUsing(fn (User $user, PolicyAbility $ability): ?bool => $this->isRefused($user, $ability) ? false : null)
            ->resources([ProductResource::class]);
    }

    private function isRefused(User $user, PolicyAbility $ability): bool
    {
        return $user->email_verified_at === null
            && in_array($ability->name, ['ProductPolicy::create', 'ProductPolicy::update', 'ProductPolicy::delete'], true);
    }
}
// #endregion users-and-access/authorization/4
