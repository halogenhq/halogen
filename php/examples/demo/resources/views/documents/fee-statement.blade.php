<!DOCTYPE html>
<html lang="{{ app()->getLocale() }}">
    <head>
        <meta charset="utf-8">
        <title>{{ __('Fee statement :month', ['month' => $month]) }}</title>
        <style>
            body { margin: 0; color: #151713; font: 11pt/1.5 "Noto Sans", sans-serif; }
            h1 { margin: 0 0 4mm; font-size: 20pt; }
            p { margin: 0; }
            table { width: 100%; margin-top: 10mm; border-collapse: collapse; }
            th, td { padding: 2.5mm 0; border-bottom: 1px solid #e5e5e2; text-align: left; vertical-align: top; }
            th { color: #62655d; font-size: 9pt; font-weight: 500; }
            th + th, td + td { padding-left: 6mm; white-space: nowrap; }
            th:last-child, td:last-child { text-align: right; font-variant-numeric: tabular-nums; }
            tr { break-inside: avoid; }
            tfoot td { border: 0; font-weight: 600; }
        </style>
    </head>
    <body>
        <h1>{{ __('Fee statement :month', ['month' => $month]) }}</h1>
        <p><strong>{{ $writer->name }}</strong></p>
        <p>{{ $writer->email }}</p>
        <table>
            <thead>
                <tr>
                    <th>{{ __('Title') }}</th>
                    <th>{{ __('Published at') }}</th>
                    <th>{{ __('Fee (VND)') }}</th>
                </tr>
            </thead>
            <tbody>
                @forelse ($posts as $post)
                    <tr>
                        <td>{{ $post->title }}</td>
                        <td>{{ $post->published_at?->setTimezone($zone)->toDateString() }}</td>
                        <td>{{ number_format((int) $post->fee, 0, '', "\u{a0}") }}</td>
                    </tr>
                @empty
                    <tr>
                        <td colspan="3">{{ __('No posts with a fee') }}</td>
                    </tr>
                @endforelse
            </tbody>
            <tfoot>
                <tr>
                    <td colspan="2">{{ __('Total') }}</td>
                    <td>{{ number_format((int) $posts->sum('fee'), 0, '', "\u{a0}") }}</td>
                </tr>
            </tfoot>
        </table>
    </body>
</html>
