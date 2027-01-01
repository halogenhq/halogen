<?php

declare(strict_types=1);

namespace Halogen\Signature;

use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\SoftDeletes;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use LogicException;

/** What `Signature` needs of a panel: its elements, the disk of the pictures and the models that hold signatures. */
final class Signatures implements Plugin
{
    /** @internal */
    public const string PAD = 'SignaturePad';

    /** @internal */
    public const string ENTRY = 'SignatureEntry';

    private ?string $disk = null;

    private ?string $directory = null;

    /** @var list<class-string<Model>> */
    private array $owners = [];

    public static function make(): self
    {
        return new self;
    }

    /**
     * Stores the pictures on the disk, a private one that signs URLs. By default on the application's. Give each panel's
     * plugin the same one.
     */
    public function disk(string $disk): self
    {
        $this->disk = $disk;

        return $this;
    }

    /** The directory of the disk, `signatures` by default. */
    public function directory(string $directory): self
    {
        $this->directory = trim($directory, '/');

        return $this;
    }

    /**
     * Deletes the signatures of the model's records with them. A record in the trash keeps its own. Name each model that has
     * signatures, since a query that deletes records tells nobody.
     *
     * @param  class-string<Model>  $model
     */
    public function owner(string $model): self
    {
        $this->owners[] = $model;

        return $this;
    }

    public function id(): string
    {
        return 'signature';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $pictures = app(Pictures::class);
        $pictures->disk = $this->disk ?? $pictures->disk;
        $pictures->directory = $this->directory ?? $pictures->directory;
        foreach ($this->owners as $owner) {
            $isTrashed = in_array(SoftDeletes::class, class_uses_recursive($owner), true);
            Event::listen('eloquent.'.($isTrashed ? 'forceDeleted' : 'deleted').": {$owner}", function (Model $record): void {
                Signed::of($record)->get()->each->delete();
            });
        }
        $panel->assetModules([
            AssetModule::embedded('signature-panel', __DIR__.'/../dist', 'signature.js')->schema(1)
                ->components([self::PAD, self::ENTRY])
                ->stylesheets(['signature.css']),
        ])->contentSecurityPolicyDisk($pictures->disk())->onBoot($this->boot(...));
    }

    private function boot(PanelInfo $panel): void
    {
        $disk = app(Pictures::class)->disk();
        $settings = config("filesystems.disks.{$disk}");
        $problem = match (true) {
            ! is_array($settings) => "config/filesystems.php has no disk [{$disk}]",
            $disk === 'public' || ($settings['visibility'] ?? null) === 'public' => "anybody reads the files of the disk [{$disk}]",
            // A bucket's policy, out of the plugin's sight, decides who reads its files, whether it has a `url` or not.
            // Building the client of another driver would cost each request some time.
            ($settings['driver'] ?? null) === 'local' && ! Storage::disk($disk)->providesTemporaryUrls() => "the disk [{$disk}] signs no URLs. Set 'serve' => true on it",
            default => null,
        };
        if ($problem !== null) {
            throw new LogicException("The [signature] plugin of the [{$panel->id}] panel keeps signatures on a private disk that signs URLs, and {$problem}. Name another with disk().");
        }
    }
}
