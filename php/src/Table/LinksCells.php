<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Widgets\ListUrl;
use Illuminate\Database\Eloquent\Model;

/** @internal */
trait LinksCells
{
    private bool $opensInNewTab = false;

    /**
     * Links each cell to the URL, unless it is null or its scheme is none of http, https, mailto and tel.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|ListUrl<*>|null)  $url
     */
    public function urlUsing(Closure $url): self
    {
        $this->url = $url;

        return $this;
    }

    public function openUrlInNewTab(): self
    {
        $this->opensInNewTab = true;

        return $this;
    }
}
