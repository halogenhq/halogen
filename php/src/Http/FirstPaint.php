<?php

declare(strict_types=1);

namespace Halogen\Http;

use BackedEnum;
use Illuminate\Http\Request;
use Illuminate\Support\Arr;
use Illuminate\Support\Str;

/**
 * What the root view paints before the renderer's bundle runs: the panel's sidebar with placeholders beside it, or the
 * login page's form, which logs in as a plain one.
 *
 * @internal
 */
final readonly class FirstPaint
{
    private const string KEPT = 'halogen.login';

    /**
     * The props that hold the title of each page, the first one set winning. The renderer words the title of the
     * others, or narrows them to their form, where the title would move.
     */
    private const array TITLES = [
        'Halogen/Dashboard' => ['dashboard.title'],
        'Halogen/Screens/Show' => ['view.title'],
        'Halogen/Activity/Index' => ['resource.navigationLabel'],
        'Halogen/Resources/Related' => ['title'],
        'Halogen/Resources/Index' => ['heading.heading', 'heading.title', 'resource.navigationLabel'],
    ];

    /** `app` for a panel's page, `auth` for a login page, and null for the error page, which paints nothing. */
    public ?string $kind;

    public string $title;

    /** How wide the page is at most, by the name of the width. */
    public string $width;

    /** @var array<mixed> */
    private array $panel;

    /** @param array<string, mixed> $props The page's own. */
    public function __construct(private string $component, private array $props, private Catalog $catalog)
    {
        $this->kind = match (true) {
            $component === 'Halogen/Error' => null,
            Str::startsWith($component, ['Halogen/Auth/', 'Halogen/OAuth/']) => 'auth',
            default => 'app',
        };
        $this->panel = self::decoded($props['panel'] ?? null);
        $this->title = $this->first(self::TITLES[$component] ?? []);
        $this->width = $this->first(['resource.maxContentWidth']) ?: $this->text('maxContentWidth');
    }

    /** @return array<mixed> What a login sends, where a plain form has text for a ticked box. */
    public static function sent(Request $request): array
    {
        $sent = $request->request->all();

        return self::isPlain($request) && ($sent['remember'] ?? null) === '1' ? [...$sent, 'remember' => true] : $sent;
    }

    /** Keeps the address and the box of a refused plain form for the next page. */
    public static function keep(Request $request, string $field): void
    {
        if (self::isPlain($request)) {
            $request->session()->flash(self::KEPT, Arr::only($request->request->all(), [$field, 'remember']));
        }
    }

    private static function isPlain(Request $request): bool
    {
        return ! $request->hasHeader('X-Inertia');
    }

    public function text(string $key): string
    {
        $value = data_get($this->panel, $key);

        return is_string($value) ? $value : '';
    }

    public function has(string $key): bool
    {
        return data_get($this->panel, $key) === true;
    }

    /** The tenant's name, where its menu shows it. */
    public function tenant(): string
    {
        return data_get($this->panel, 'tenant.menu') === null ? '' : $this->text('tenant.name');
    }

    public function breakpoint(): string
    {
        return $this->text('sidebar.breakpoint') ?: 'lg';
    }

    /**
     * The groups of the sidebar, the first with the dashboard and the items without a group. A folded one shows none.
     *
     * @return list<array{label: string, items: list<array{label: string, icon: ?string, isChild: bool}>}>
     */
    public function groups(): array
    {
        $first = [];
        if ($this->text('homeUrl') === '') {
            $home = $this->text('homeLabel');
            $icon = $this->text('icons.dashboardNavigationItem');
            $first[] = ['label' => $home === '' ? $this->catalog->message('pages.dashboard.title') : $home, 'icon' => self::drawing(self::held($this->panel['iconNodes'] ?? null)[$icon] ?? null), 'isChild' => false];
        }
        $groups = [];
        foreach (self::held($this->panel['navigation'] ?? null) as $group) {
            $group = self::held($group);
            $label = $group['label'] ?? null;
            if (! is_string($label)) {
                $first = [...$first, ...self::items($group)];

                continue;
            }
            $isFolded = ($group['collapsible'] ?? false) === true && ($group['collapsed'] ?? false) === true;
            $groups[] = ['label' => $label, 'items' => $isFolded ? [] : self::items($group)];
        }

        return [['label' => '', 'items' => $first], ...$groups];
    }

    /**
     * The login page's form, labeled as the page's own fields are, with the error of a refused login. Null on a page without one.
     *
     * @return array{url: string, title: string, submit: string, field: string, type: string, value: string, error: string, password: string, isRemembered: bool, idle: string, labels: array{login: string, password: string, remember: ?string}}|null
     */
    public function login(Request $request): ?array
    {
        // A panel without a password login has no form.
        if ($this->component !== 'Halogen/Auth/Login' || ! isset($this->props['form'])) {
            return null;
        }
        $page = self::decoded(array_intersect_key($this->props, ['url' => true, 'errors' => true, 'form' => true]));
        $field = $this->text('loginField');
        $isEmail = $field === 'email';
        $own = array_column(self::held(data_get($page, 'form.components')), null, 'name');
        $of = function (string $name, string $what, string $fallback) use ($own): string {
            $value = data_get($own, "{$name}.{$what}");

            return is_string($value) && $value !== '' ? $value : $fallback;
        };
        $error = data_get($page, "errors.{$field}");
        $error = is_array($error) ? $error[0] ?? null : $error;
        $kept = self::held($request->hasSession() ? $request->session()->get(self::KEPT) : null);
        $old = $kept[$field] ?? null;

        return [
            'url' => is_string($page['url'] ?? null) ? $page['url'] : '',
            'title' => $this->catalog->message('auth.login.title'),
            'submit' => $this->catalog->message('auth.login.actions.login'),
            'field' => $field,
            'type' => $isEmail ? 'email' : 'text',
            'value' => is_string($old) ? $old : $of($field, 'default', ''),
            'error' => is_string($error) ? $error : '',
            'password' => $of('password', 'default', ''),
            'isRemembered' => isset($kept['remember']),
            'idle' => match (true) {
                isset($this->props['hasExpired']) => $this->catalog->message('auth.login.expired'),
                is_int($this->props['idleTimeout'] ?? null) => $this->catalog->choice('auth.login.idle', intdiv($this->props['idleTimeout'], 60)),
                default => '',
            },
            'labels' => [
                'login' => $of($field, 'label', $isEmail ? $this->catalog->message('auth.login.fields.email') : Str::ucfirst(str_replace('_', ' ', $field))),
                'password' => $of('password', 'label', $this->catalog->message('auth.login.fields.password')),
                'remember' => ! isset($own['remember']) ? null : $of('remember', 'label', $this->catalog->message('auth.login.fields.remember')),
            ],
        ];
    }

    /**
     * @param  array<mixed>  $group
     * @return list<array{label: string, icon: ?string, isChild: bool}>
     */
    private static function items(array $group): array
    {
        $drawings = self::held($group['iconNodes'] ?? null);
        $items = [];
        foreach (self::held($group['items'] ?? null) as $item) {
            $icon = data_get($item, 'icon');
            $items[] = ['label' => self::label($item), 'icon' => self::drawing(is_string($icon) ? $drawings[$icon] ?? null : null), 'isChild' => false];
            foreach (self::held(data_get($item, 'children')) as $child) {
                $items[] = ['label' => self::label($child), 'icon' => null, 'isChild' => true];
            }
        }

        return $items;
    }

    /** @param list<string> $keys Of the page's own props. */
    private function first(array $keys): string
    {
        foreach ($keys as $key) {
            $value = data_get($this->props, $key);
            $value = $value instanceof BackedEnum ? $value->value : $value;
            if (is_string($value) && $value !== '') {
                return $value;
            }
        }

        return '';
    }

    private static function label(mixed $item): string
    {
        $label = data_get($item, 'label');

        return is_string($label) ? $label : '';
    }

    /** The elements of an icon, each name and value escaped. Null for one that the renderer or the host's module draws. */
    private static function drawing(mixed $nodes): ?string
    {
        if (! is_array($nodes)) {
            return null;
        }
        $drawn = '';
        foreach ($nodes as $node) {
            if (! is_array($node) || ! is_string($node[0] ?? null)) {
                return null;
            }
            $drawn .= '<'.e($node[0]);
            foreach (is_array($node[1] ?? null) ? $node[1] : [] as $name => $value) {
                $drawn .= ' '.e((string) $name).'="'.e(is_scalar($value) ? (string) $value : '').'"';
            }
            $drawn .= '/>';
        }

        return $drawn;
    }

    /** @return array<mixed> */
    private static function held(mixed $value): array
    {
        return is_array($value) ? $value : [];
    }

    /** @return array<mixed> A prop as the browser reads it. */
    private static function decoded(mixed $value): array
    {
        return self::held(json_decode(json_encode($value, JSON_THROW_ON_ERROR), associative: true));
    }
}
