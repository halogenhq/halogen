<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\AssetModule;
use Halogen\Cluster;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use Halogen\Tenancy\CurrentTenant;
use LogicException;

/**
 * Lets the team word the emails that the application sends. Each has a page of its texts, one a language, from an
 * `EmailTextResource` of the panel. The application's gate says who reads them, as `viewEmailTexts`, and who changes them,
 * as `manageEmailTexts`.
 */
final class EmailTexts implements Plugin
{
    /** @internal */
    public const string PREVIEW = 'EmailTextsPreview';

    /**
     * @internal
     *
     * @var class-string<Cluster>|null
     */
    public private(set) ?string $cluster = null;

    /** @internal */
    public private(set) ?string $navigationGroup = null;

    /** @var array<string, string> */
    private array $locales = [];

    private bool $hasTenantTexts = false;

    private ?PanelInfo $panel = null;

    public static function make(): self
    {
        return new self;
    }

    /** Adds a language, as in `locale('vi', 'Tiếng Việt')`. Without any, the texts are in the panel's `contentLocale()`s, or in the languages that it speaks. */
    public function locale(string $tag, string $name): self
    {
        $this->locales[$tag] = $name;

        return $this;
    }

    /** Gives each tenant texts of its own, over the application's. A mailable names its tenant in `emailTextTenant()`. */
    public function tenantTexts(): self
    {
        $this->hasTenantTexts = true;

        return $this;
    }

    /** @param class-string<Cluster> $cluster Holds the pages, in place of the plugin's own. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    /** Files the pages in this group of the sidebar, in place of a cluster. */
    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'email-texts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->assetModules([
            AssetModule::embedded('email-texts-panel', __DIR__.'/../dist', 'email-texts.js')->schema(1)
                ->components([self::PREVIEW])
                ->stylesheets(['email-texts.css']),
        ])->onBoot(function (PanelInfo $info): void {
            if ($this->hasTenantTexts && $info->tenant === null) {
                throw new LogicException("tenantTexts() of the [email-texts] plugin needs the [{$info->id}] panel to have tenants: call tenant() on the panel, or leave tenantTexts() out.");
            }
            $this->panel = $info;
        });
    }

    /**
     * @internal
     *
     * @return array<string, string> The name of each language by its tag.
     */
    public function locales(): array
    {
        if ($this->locales !== []) {
            return $this->locales;
        }
        $content = $this->panel->contentLocales ?? [];
        $tags = $this->panel->locales ?? [app()->getLocale()];

        return $content !== [] ? $content : array_combine($tags, $tags);
    }

    /** @internal The tag as the plugin spells it. */
    public function localeOf(string $tag): ?string
    {
        return array_find_key($this->locales(), fn (string $name, string $locale): bool => StoredText::isLocale($locale, $tag));
    }

    /** @internal Whose texts the panel writes. */
    public function scope(): string
    {
        if (! $this->hasTenantTexts) {
            return StoredTexts::APPLICATION;
        }
        $key = app(CurrentTenant::class)->get()?->getKey();

        return is_scalar($key) ? (string) $key : throw new LogicException('The [email-texts] plugin keeps the texts of each tenant, and there is none here.');
    }

    /**
     * @internal
     *
     * @return list<string> Whose texts a test reads, the nearest first.
     */
    public function scopes(): array
    {
        return array_values(array_unique([$this->scope(), StoredTexts::APPLICATION]));
    }
}
