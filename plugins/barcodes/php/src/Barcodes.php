<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Halogen\AssetModule;
use Halogen\Eloquent\Column;
use Halogen\HookComponent;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use Halogen\Schema\RenderHook;
use Halogen\Security\Directive;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/** The elements of `Barcode`, the page of its labels, and a button in the top bar that opens the record of a scanned code. */
final class Barcodes implements Plugin
{
    /** Who may use the button and the page of the labels. Everyone in the panel, unless the application defines it. */
    public const string ABILITY = 'useBarcodes';

    /** @internal */
    public const string INPUT = 'BarcodesInput';

    /** @internal */
    public const string IMAGE = 'BarcodesImage';

    /** @internal */
    public const string SCAN = 'BarcodesScan';

    /** @internal */
    public const string LABELS = 'BarcodesLabels';

    /** @var list<Column<Model, mixed>> */
    private array $columns = [];

    /**
     * @internal What the search of a code reads: each column, with the resource that opens its records.
     *
     * @var list<array{Column<Model, mixed>, class-string<\Halogen\Resource<Model>>}>
     */
    public private(set) array $lookups = [];

    private bool $hasCamera = false;

    public static function make(): self
    {
        return new self;
    }

    /**
     * Puts Scan in the top bar, which opens the record whose column holds the scanned code. Call it once for each column. The
     * search takes the records that the user may view in the panel's resource of the model, and reads the whole text.
     *
     * @param  Column<Model, mixed>  $column  Of text, with an index: `(new Columns(Order::class))->number`.
     */
    public function opens(Column $column): self
    {
        $this->columns[] = $column;

        return $this;
    }

    /**
     * Reads a code with the camera of a phone or a computer too, in `Barcode::input()` and behind Scan. The reader is
     * WebAssembly, so this adds `'wasm-unsafe-eval'` to the `script-src` of the panel's Content Security Policy.
     *
     * The browser gives the camera to a page over HTTPS alone, and to none that answers `Permissions-Policy: camera=()`.
     */
    public function camera(): self
    {
        $this->hasCamera = true;

        return $this;
    }

    public function id(): string
    {
        return 'barcodes';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->assetModules([
            AssetModule::embedded('barcodes-panel', __DIR__.'/../dist', 'barcodes.js')->schema(1)
                ->components([self::INPUT, self::IMAGE, self::SCAN])
                ->pages([self::LABELS])
                ->stylesheets(['barcodes.css']),
        ])->pages([LabelsPage::class]);
        if ($this->hasCamera) {
            $panel->contentSecurityPolicy(Directive::ScriptSrc, ["'wasm-unsafe-eval'"]);
        }
        if ($this->columns === []) {
            return;
        }
        $panel->renderHooks([
            HookComponent::make(RenderHook::TopbarEnd, self::SCAN)
                ->propsUsing(fn (): array => ['url' => LabelsPage::handlerUrl('scan'), 'labels' => self::words(), 'camera' => $this->cameraWords()])
                ->visibleFor(self::ABILITY),
        ])->onBoot($this->boot(...));
    }

    private function boot(PanelInfo $panel): void
    {
        $this->lookups = array_map(function (Column $column) use ($panel): array {
            [$model, $name] = [$column->model(), $column->name()];
            $resource = array_find($panel->resources, fn (string $resource): bool => app($resource)->model() === $model);
            if ($resource === null) {
                throw new LogicException("Barcodes::opens(): the [{$panel->id}] panel has no resource of {$model}, so nothing opens its [{$name}].");
            }
            if (! in_array($column->cast(), [null, 'string'], true)) {
                throw new LogicException("Barcodes::opens(): [{$name}] of {$model} isn't text, and a code is.");
            }

            return [$column, $resource];
        }, $this->columns);
    }

    /**
     * @internal
     *
     * @return array<string, string>|null
     */
    public function cameraWords(): ?array
    {
        return $this->hasCamera ? [
            'use' => __('Use the camera'),
            'hint' => __('Hold the code in front of the camera.'),
            'light' => __('Flashlight'),
            'stop' => __('Stop the camera'),
            'refused' => __("The browser lets this page use no camera. Allow it in the page's settings, or type the code."),
            'missing' => __('This device has no camera. Type the code.'),
            'busy' => __('Another application uses the camera. Close it, or type the code.'),
            'failed' => __("The camera can't read codes now. Type the code."),
        ] : null;
    }

    /** @return array<string, string> */
    private static function words(): array
    {
        return [
            'scan' => __('Scan'),
            'title' => __('Scan a code'),
            'code' => __('Scan or type a code'),
            'searching' => __('Looking for :code'),
            'none' => __('Nothing here has the code :code.'),
            'several' => __('Several records have the code :code.'),
            'failed' => __('The search failed. Scan the code again.'),
            'close' => __('Close'),
        ];
    }
}
