<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\HookComponent;
use Halogen\HookPage;
use Halogen\Navigation\NavigationProblems;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RenderHook;
use Halogen\Schema\RenderHookComponent;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Inertia\RenderContext;
use JsonException;

/**
 * The components that the layout renders in its places.
 *
 * @internal
 */
final readonly class RenderHooks
{
    // The document's, and those of the pages that a guest opens.
    private const array FOR_GUESTS = [
        RenderHook::HeadEnd,
        RenderHook::BodyEnd,
        RenderHook::LoginFormBefore,
        RenderHook::LoginFormAfter,
        RenderHook::RequestPasswordResetFormBefore,
        RenderHook::RequestPasswordResetFormAfter,
        RenderHook::ResetPasswordFormBefore,
        RenderHook::ResetPasswordFormAfter,
    ];

    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private ResourceAccess $access) {}

    /** @return list<RenderHookComponent> */
    public function shown(Request $request, bool $isMember): array
    {
        $here = $this->resource($request);
        // A nested resource's pages have the path of their parent.
        $path = fn (string $class): string => $here !== null && $here::class === $class ? $here->path() : $this->resources->get($class)->declaredPath();
        $shown = [];
        foreach ($this->panel->extensions->hooks as $key => $hook) {
            $resources = $this->resourcesOf($hook);
            if (! $this->isShown($hook, $isMember) || ($hook->resources !== [] && $resources === [])) {
                continue;
            }
            $shown[] = new RenderHookComponent(
                component: $hook->component,
                hook: $hook->hook,
                props: $hook->propsUsing === null ? new Map($hook->props) : null,
                pages: $hook->pages ?: Absent::Property,
                propsKey: $hook->propsUsing === null ? Absent::Property : (string) $key,
                resources: array_map($path, $resources) ?: Absent::Property,
            );
        }

        return $shown;
    }

    public function computesProps(bool $aboveContent): bool
    {
        return array_any($this->panel->extensions->hooks, fn (HookComponent $hook): bool => $hook->propsUsing !== null && $hook->hook->isAboveContent() === $aboveContent);
    }

    /** @return Map<mixed> The computed props of the page's components, by their keys. */
    public function props(RenderContext $context, Authenticatable $user, bool $aboveContent): Map
    {
        $component = PageComponent::tryFrom($context->component);
        $hooks = array_filter($this->panel->extensions->hooks, fn (HookComponent $hook): bool => $hook->hook->isAboveContent() === $aboveContent
            && ($hook->pages === [] || in_array($component, $hook->pages, true)));
        $page = $this->page($context->request);
        $props = [];
        foreach ($hooks as $key => $hook) {
            $isHere = $hook->resources === [] || in_array($page->resource, $hook->resources, true);
            if ($hook->propsUsing !== null && $isHere && $this->isShown($hook, isMember: true)) {
                /** @var array<string, mixed> $computed */
                $computed = ($hook->propsUsing)($user, $page);
                $props[(string) $key] = new Map($computed);
            }
        }

        return new Map($props);
    }

    /** @return list<string> */
    public static function problems(PanelDefinition $panel, AssetModules $modules): array
    {
        $problems = [];
        foreach ($panel->extensions->hooks as $hook) {
            $at = "renderHooks(): [{$hook->component}] at [{$hook->hook->value}]";
            if (! $modules->lists($hook->component)) {
                $problems[] = "{$at} is a component that no module of assetModules() lists: register it in one, and name it in the module's components().";
            }
            $problems[] = NavigationProblems::ofAbility($at, $hook->ability, $hook->abilityModel);
            try {
                json_encode($hook->props, JSON_THROW_ON_ERROR);
            } catch (JsonException $error) {
                $problems[] = "{$at} has props that JSON can't hold: {$error->getMessage()}.";
            }
        }

        return array_values(array_filter($problems));
    }

    private function isShown(HookComponent $hook, bool $isMember): bool
    {
        return $isMember
            ? $this->access->allowsItem($hook)
            : $hook->ability === null && $hook->propsUsing === null && in_array($hook->hook, self::FOR_GUESTS, true);
    }

    /** @return list<class-string<\Halogen\Resource<*>>> A plugin may name a resource that this panel lacks. */
    private function resourcesOf(HookComponent $hook): array
    {
        return array_values(array_filter($hook->resources, fn (string $class): bool => isset($this->resources->all()[$class])));
    }

    /** @return \Halogen\Resource<Model>|null What the route is of. */
    private function resource(Request $request): ?Resource
    {
        $route = $request->route();
        $name = $route instanceof Route ? $route->parameter('resource') : null;

        return is_string($name) ? $this->resources->get($name) : null;
    }

    /** A request may ask for these props in place of a page that would refuse it, so the record is found and checked here. */
    private function page(Request $request): HookPage
    {
        $resource = $this->resource($request);
        if ($resource instanceof PageResource) {
            [$resource, $record] = [$resource->parentResource(), $resource->parentRecord()];
        } else {
            $route = $request->route();
            $key = $route instanceof Route ? $route->parameter('record') : null;
            // One without its parent is under a record that the user may not view.
            $record = $resource?->isPlaced() && is_string($key) ? RecordQuery::ofRoute($resource, $key)->first() : null;
        }
        if ($resource === null) {
            return new HookPage;
        }
        $opens = $record !== null && ($this->access->allows($resource, 'view', $record) || $this->access->allows($resource, 'update', $record));

        return new HookPage($resource::class, $opens ? $record : null);
    }
}
