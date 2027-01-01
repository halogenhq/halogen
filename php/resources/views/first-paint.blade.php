@if ($paint->kind === 'app')
    <div data-halogen-shell="app" data-breakpoint="{{ $paint->breakpoint() }}" @if ($paint->has('sidebar.isCollapsed')) data-collapsed @elseif ($paint->collapses()) data-collapses @endif aria-hidden="true" @style([
        "--shell-width: {$paint->text('sidebar.width')}" => $paint->text('sidebar.width') !== '',
        "--shell-width-collapsed: {$paint->text('sidebar.collapsedWidth')}" => $paint->text('sidebar.collapsedWidth') !== '',
    ])>
        @if (! $paint->has('topNavigation') && ! $paint->has('withoutNavigation'))
            <div class="sidebar">
                <div class="head">
                    <div class="brand">{{ $paint->text('brandName') }}</div>
                    @if ($paint->tenant() !== '')
                        <div class="tenant">{{ $paint->tenant() }}</div>
                    @endif
                </div>
                @foreach ($paint->groups() as $group)
                    <div class="group">
                        @if ($group['label'] !== '')
                            <div class="label">{{ $group['label'] }}</div>
                        @endif
                        @foreach ($group['items'] as $item)
                            <div @class(['item', 'child' => $item['isChild']])>
                                @if ($item['icon'] !== null)
                                    <svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{!! $item['icon'] !!}</svg>
                                @elseif (! $item['isChild'])
                                    <span class="icon place"></span>
                                @endif
                                {{ $item['label'] }}
                            </div>
                        @endforeach
                    </div>
                @endforeach
            </div>
        @endif
        <div class="main">
            @unless ($paint->has('withoutTopbar'))
                <div class="header"></div>
            @endunless
            <div class="content" @style([
                "max-width: calc(var(--container-{$paint->formWidth}) + 3rem)" => $paint->formWidth !== '',
                "max-width: var(--container-{$paint->width}, none)" => $paint->formWidth === '' && $paint->width !== '',
                'max-width: 96rem' => $paint->formWidth === '' && $paint->width === '' && $paint->isWide(),
            ])>
                @if ($paint->hangsOnForm && $paint->title !== '')
                    <div class="title of-form"><bdi>{{ $paint->title }}</bdi></div>
                    <div class="bar title beside-form"></div>
                @elseif ($paint->title !== '')
                    <div class="title"><bdi>{{ $paint->title }}</bdi></div>
                @else
                    <div class="bar title"></div>
                @endif
                <div class="bar" style="height: 2rem; max-width: 24rem"></div>
                <div class="bar" style="height: 20rem"></div>
            </div>
        </div>
    </div>
@elseif ($login !== null)
    <div data-halogen-shell="auth" data-halogen-auth-page>
        <form class="card" method="post" action="{{ $login['url'] }}" data-halogen-login>
            @csrf
            <h1>{{ $login['title'] }}</h1>
            @if ($login['idle'] !== '')
                <p class="notice">{{ $login['idle'] }}</p>
            @endif
            <div class="field">
                <label for="halogen-login-{{ $login['field'] }}">{{ $login['labels']['login'] }}</label>
                <input id="halogen-login-{{ $login['field'] }}" name="{{ $login['field'] }}" type="{{ $login['type'] }}" autocomplete="username" required autofocus value="{{ $login['value'] }}" @if ($login['error'] !== '') aria-invalid="true" aria-describedby="halogen-login-error" @endif>
                @if ($login['error'] !== '')
                    <p id="halogen-login-error" class="error">{{ $login['error'] }}</p>
                @endif
            </div>
            <div class="field">
                <label for="halogen-login-password">{{ $login['labels']['password'] }}</label>
                <input id="halogen-login-password" name="password" type="password" autocomplete="current-password" required value="{{ $login['password'] }}">
            </div>
            @if ($login['labels']['remember'] !== null)
                <label class="check">
                    <input name="remember" type="checkbox" value="1" @checked($login['isRemembered'])>
                    {{ $login['labels']['remember'] }}
                </label>
            @endif
            <button type="submit">{{ $login['submit'] }}</button>
        </form>
    </div>
@elseif ($paint->kind === 'auth')
    <div data-halogen-shell="auth" data-halogen-auth-page aria-hidden="true">
        <div class="card">
            <div class="bar" style="height: 2rem; width: 60%"></div>
            <div class="bar" style="height: 2.5rem"></div>
            <div class="bar" style="height: 2.5rem"></div>
            <div class="bar" style="height: 2.5rem"></div>
        </div>
    </div>
@endif
