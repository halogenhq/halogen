<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Tenancy\HasTenants;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;
use LogicException;

final class Panel
{
    private string $path;

    private ?string $brandName = null;

    private ?Renderer $renderer = null;

    private ?string $guard = null;

    private ?string $access = null;

    private int $loginRateLimit = 5;

    /** @var class-string<Model&Tenant>|null */
    private ?string $tenant = null;

    /** @var list<class-string<Resource<*>>> */
    private array $resources = [];

    private ?string $filesDisk = null;

    private function __construct(private readonly string $id)
    {
        $this->path = $id;
    }

    /** @param string $id In kebab case. The panel is served at `/{id}` unless `path()` says otherwise. */
    public static function make(string $id): self
    {
        if (preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $id) !== 1) {
            throw new InvalidArgumentException("The panel's ID [{$id}] isn't in kebab case: use lowercase letters and digits between single dashes, such as `admin`.");
        }

        return new self($id);
    }

    public function path(string $path): self
    {
        $this->path = trim($path, '/');

        return $this;
    }

    /** The application's name, unless set. */
    public function brandName(string $name): self
    {
        $this->brandName = $name;

        return $this;
    }

    /** @param class-string<Renderer> $renderer */
    public function renderer(string $renderer): self
    {
        $this->renderer = new $renderer;

        return $this;
    }

    /** The guard of `config/auth.php` that the users log in to. The application's default, unless set. */
    public function guard(string $guard): self
    {
        $this->guard = $guard;

        return $this;
    }

    /** The ability that lets a user in, as `Gate::define()` names it. Only a user whom it allows opens the panel. */
    public function accessFor(string $ability): self
    {
        $this->access = $ability;

        return $this;
    }

    /** How many logins may fail each minute from one network, which many colleagues may share. Five, unless set. */
    public function loginRateLimit(int $perMinute): self
    {
        if ($perMinute < 1) {
            throw new InvalidArgumentException('A login rate limit lets at least one login fail each minute.');
        }
        $this->loginRateLimit = $perMinute;

        return $this;
    }

    /**
     * The model that the panel's users belong to and work under, such as a publication. The panel's pages answer under
     * `/{panel}/{tenant}`, and a tenant that the user doesn't belong to is a 404. The users' model implements
     * {@see HasTenants}.
     *
     * @param  class-string<Model&Tenant>  $model
     */
    public function tenant(string $model): self
    {
        $this->tenant = $model;

        return $this;
    }

    /** @param list<class-string<Resource<*>>> $resources */
    public function resources(array $resources): self
    {
        $this->resources = [...$this->resources, ...$resources];

        return $this;
    }

    /** The disk where an upload waits for its form's save. It has to be private. The application's default, unless set. */
    public function filesDisk(string $disk): self
    {
        $this->filesDisk = $disk;

        return $this;
    }

    /** @internal */
    public function definition(): PanelDefinition
    {
        return new PanelDefinition(
            id: $this->id,
            path: $this->path,
            brandName: $this->brandName,
            renderer: $this->renderer?->bundle()
                ?? throw new LogicException("The [{$this->id}] panel has no renderer: choose one with `renderer()`."),
            guard: $this->guard ?? config()->string('auth.defaults.guard'),
            access: $this->access
                ?? throw new LogicException("The [{$this->id}] panel lets nobody in: name the ability that does with `accessFor()`."),
            loginRateLimit: $this->loginRateLimit,
            tenant: $this->tenant,
            resources: $this->resources,
            filesDisk: $this->filesDisk ?? config()->string('filesystems.default'),
        );
    }
}
