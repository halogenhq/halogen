<?php

declare(strict_types=1);

namespace Docs\Integrations;

use App\Models\Store;
use App\Models\User;
use Docs\Navigation\UserMenu\CancelUnpaidOrders;
use Docs\Relations\SupplierResource;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Ai\IdentityProvider;
use Halogen\Ai\OAuthServer;
use Halogen\Api\Api;
use Halogen\Assistant\Assistant;
use Halogen\Mcp\Mcp;
use Halogen\Navigation\MenuItem;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Schema\AiScope;

final class Snippets
{
    public static function api(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region integrations/http-api/1
            ->accessTokens()
            ->api(Api::make());
        // #endregion integrations/http-api/1
    }

    public static function apiSettings(Panel $panel): Panel
    {
        // #region integrations/http-api/settings
        return $panel->api(
            Api::make()
                ->search()
                ->rateLimit(300)
                ->writeRateLimit(60),
        );
        // #endregion integrations/http-api/settings
    }

    public static function mcp(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region integrations/mcp-server/1
            ->accessTokens()
            ->mcp(Mcp::make());
        // #endregion integrations/mcp-server/1
    }

    public static function mcpLimits(Panel $panel): Panel
    {
        // #region integrations/mcp-server/4
        return $panel->mcp(Mcp::make()->rateLimit(60)->writeRateLimit(20));
        // #endregion integrations/mcp-server/4
    }

    public static function mcpInstructions(Panel $panel): Panel
    {
        // #region integrations/mcp-server/instructions
        return $panel->mcp(Mcp::make()->instructions('An order ships once it is paid. A product runs low under ten units in stock.'));
        // #endregion integrations/mcp-server/instructions
    }

    public static function mcpWithoutScreens(Panel $panel): Panel
    {
        // #region integrations/mcp-server/without-screens
        return $panel->mcp(Mcp::make()->withoutScreens());
        // #endregion integrations/mcp-server/without-screens
    }

    public static function mcpOrigins(Panel $panel): Panel
    {
        // #region integrations/mcp-server/origins
        return $panel->mcp(Mcp::make()->allowedOrigins('https://chat.example.com'));
        // #endregion integrations/mcp-server/origins
    }

    public static function tokens(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region integrations/access/1
            ->accessTokens()
            ->maxTokenLifetime(30)
            ->mcp(Mcp::make());
        // #endregion integrations/access/1
    }

    public static function readOrders(): Grant
    {
        // #region integrations/access/3
        return Grant::make(AiScope::Read)->only(['orders', 'products']);
        // #endregion integrations/access/3
    }

    public static function mixedScopes(): Grant
    {
        // #region integrations/access/mixed-scopes
        return Grant::make(AiScope::Read)->with(Grant::make(AiScope::Write)->only(['orders']));
        // #endregion integrations/access/mixed-scopes
    }

    public static function readOrdersOf(Store $store): Grant
    {
        // #region integrations/access/only-tenants
        return Grant::make(AiScope::Read)->only(['orders'])->onlyTenants([$store]);
        // #endregion integrations/access/only-tenants
    }

    public static function revokeTokens(AccessTokens $tokens, User $user): void
    {
        // #region integrations/access/revoke
        foreach ($tokens->of('admin', $user)->get() as $token) {
            $tokens->revoke('admin', $user, $token->id);
        }
        // #endregion integrations/access/revoke
    }

    public static function oauth(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region integrations/oauth/1
            ->oauth(OAuthServer::make())
            ->mcp(Mcp::make())
            ->api(Api::make());
        // #endregion integrations/oauth/1
    }

    public static function registration(Panel $panel): Panel
    {
        // #region integrations/oauth/dynamic-registration
        return $panel->oauth(OAuthServer::make()->dynamicClientRegistration());
        // #endregion integrations/oauth/dynamic-registration
    }

    public static function identityProvider(Panel $panel): Panel
    {
        return $panel->oauth(OAuthServer::make()->identityProvider(
            IdentityProvider::make('https://login.example.com', 'https://login.example.com/.well-known/jwks.json')
                ->tenant('acme'),
        ));
    }

    public static function panelAction(Panel $panel): Panel
    {
        // #region integrations/resource-access/panel-action
        return $panel
            ->userMenuItems([MenuItem::action(CancelUnpaidOrders::class)])
            ->assistant(Assistant::make()->action(CancelUnpaidOrders::class))
            ->mcp(Mcp::make()->action(CancelUnpaidOrders::class))
            ->api(Api::make()->action(CancelUnpaidOrders::class));
        // #endregion integrations/resource-access/panel-action
    }

    public static function openPanel(Panel $panel): Panel
    {
        // #region integrations/resource-access/open-panel
        return $panel->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi());
        // #endregion integrations/resource-access/open-panel
    }

    public static function openPlugin(Panel $panel): Panel
    {
        // #region integrations/resource-access/open-plugin
        return $panel->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $resource instanceof SupplierResource
            ? $additions->openToAi()
            : null);
        // #endregion integrations/resource-access/open-plugin
    }
}
