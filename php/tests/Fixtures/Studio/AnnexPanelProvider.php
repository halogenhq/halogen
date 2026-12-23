<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Accounts\Login;
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\HookPage;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\PanelProvider;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RenderHook;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\UserResource;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Http\Request;
use Illuminate\Routing\Router;

final class AnnexPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('annex')->renderer(PlainRenderer::class)->accessFor('open-admin')->login(Login::class)
            ->resources([StoryResource::class])
            ->pages([SettingsPage::class])
            ->assetModules([AssetModule::make('/build/studio/extensions.js')->components(['Help', 'Deadlines', 'Links'])->stylesheets(['/build/studio/extensions.css'])])
            ->stylesheet('/build/print.css')
            ->renderHooks([
                HookComponent::make(RenderHook::LoginFormAfter, 'Help')->props(['email' => 'desk@example.com']),
                HookComponent::make(RenderHook::BodyEnd, 'Help')->visibleFor('change-settings'),
                HookComponent::make(RenderHook::SidebarNavEnd, 'Deadlines'),
                HookComponent::make(RenderHook::PageHeaderHeadingAfter, 'Links')
                    ->resources([StoryResource::class, UserResource::class])
                    ->pages([PageComponent::ResourcesEdit])
                    ->propsUsing(fn (User $user, HookPage $page): array => ['for' => $user->name, 'story' => $page->record instanceof Post ? $page->record->title : null]),
                HookComponent::make(RenderHook::BodyEnd, 'Links')->propsUsing(fn (User $user, HookPage $page): array => ['resource' => $page->resource, 'record' => $page->record?->getKey()]),
                HookComponent::make(RenderHook::TopbarEnd, 'Links')->visibleFor('change-settings')->propsUsing(fn (User $user): array => []),
                HookComponent::make(RenderHook::TopbarEnd, 'Links')->resources([UserResource::class]),
            ])
            ->routes(fn (Router $router) => $router->post('status', fn (Request $request): array => ['open' => true, 'member' => $request->user() !== null])->name('status'))
            ->authenticatedRoutes(function (Router $router): void {
                $router->get('stories/calendar', fn (Request $request): array => ['for' => $request->user()?->getAuthIdentifier()])->name('calendar');
            })
            ->onBoot(fn (PanelInfo $panel) => config(["studio.{$panel->id}" => [$panel->path, $panel->resources, app()->isBooted()]]));
    }
}
