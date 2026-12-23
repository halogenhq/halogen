<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Seeder;
use Illuminate\Support\Str;

/**
 * Orders grow each week, so a week's figures rise against the week before. A status follows its order's age, with one in
 * seventeen cancelled.
 */
final class SalesSeeder extends Seeder
{
    private const int ORDERS = 320;

    // How many days back the first order and the first customer go.
    private const int ORDER_DAYS = 180;

    private const int CUSTOMER_DAYS = 400;

    // Each customer's country, by name, the oldest first.
    private const array CUSTOMERS = [
        'Mia Mitchell' => 'Australia',
        'Ethan Carter' => 'United States',
        'Poppy Turner' => 'United Kingdom',
        'Oliver Shaw' => 'United Kingdom',
        'Isabela Souza' => 'Brazil',
        'Sofia Russo' => 'Italy',
        'Aarav Gupta' => 'India',
        'Álvaro García' => 'Spain',
        'Hugo Fontaine' => 'France',
        'Lena Fischer' => 'Germany',
        'Noah Williams' => 'Canada',
        'Yuki Tanaka' => 'Japan',
        'Chloé Martin' => 'France',
        'Lucas Silva' => 'Brazil',
        'Emma Johansson' => 'Sweden',
        'Liam O\'Brien' => 'Ireland',
        'Mei Lin' => 'Singapore',
        'Jonas Becker' => 'Germany',
        'Ava Thompson' => 'United States',
        'Mateo López' => 'Mexico',
        'Freya Nielsen' => 'Denmark',
        'Ravi Patel' => 'India',
        'Grace Kim' => 'South Korea',
        'Daniel Novak' => 'Czechia',
        'Amelia Brown' => 'Australia',
        'Lars Berg' => 'Norway',
        'Zoe Anderson' => 'Canada',
        'Marco Bianchi' => 'Italy',
        'Hana Sato' => 'Japan',
        'Jack Wilson' => 'New Zealand',
        'Elena Popescu' => 'Romania',
        'Sebastian Wagner' => 'Austria',
        'Nora Hansen' => 'Norway',
        'Diego Fernández' => 'Argentina',
        'Charlotte Davies' => 'United Kingdom',
        'Minh Nguyen' => 'Vietnam',
        'Anna Kowalska' => 'Poland',
        'James Miller' => 'United States',
        'Sara Lindqvist' => 'Sweden',
        'Tomás Costa' => 'Portugal',
        'Layla Hassan' => 'United Arab Emirates',
        'Finn de Vries' => 'Netherlands',
        'Ruby Clarke' => 'Australia',
        'Kenji Watanabe' => 'Japan',
        'Isla Murray' => 'United Kingdom',
        'Matteo Romano' => 'Italy',
        'Priya Sharma' => 'India',
        'Leo Dubois' => 'Belgium',
        'Harper Moore' => 'United States',
        'Aisha Okafor' => 'Nigeria',
        'Felix Weber' => 'Switzerland',
        'Valentina Rossi' => 'Italy',
        'Samuel Cohen' => 'Israel',
        'Ingrid Larsen' => 'Denmark',
        'Arjun Mehta' => 'India',
        'Clara Schmidt' => 'Germany',
        'Benjamin Lee' => 'Canada',
        'Lucía Martínez' => 'Spain',
        'Theo Walker' => 'United Kingdom',
        'Maya Rosen' => 'United States',
    ];

    public function run(): void
    {
        $now = CarbonImmutable::now()->startOfSecond();
        $customers = [];
        foreach (array_keys(self::CUSTOMERS) as $index => $name) {
            $joined = $now->subMinutes($this->minutesAgo($index, count(self::CUSTOMERS), self::CUSTOMER_DAYS));
            $customers[] = [
                'name' => $name,
                'email' => Str::slug($name, '.').'@example.com',
                'country' => self::CUSTOMERS[$name],
                'created_at' => $joined,
                'updated_at' => $joined,
            ];
        }
        Customer::query()->insert($customers);

        $customers = Customer::query()->orderBy('id')->get();
        $products = Product::query()->whereNot('status', ProductStatus::Draft)->orderBy('id')->get();
        $items = [];
        for ($index = 0; $index < self::ORDERS; $index++) {
            $minutes = $this->minutesAgo($index, self::ORDERS, self::ORDER_DAYS);
            $placed = $now->subMinutes($minutes);
            // An order's customer joined before it, so the older orders go to the older customers.
            $joined = $customers->filter(fn (Customer $customer): bool => $customer->created_at?->isBefore($placed) === true)->count();
            $customer = $customers[($index * 37 + 11) % max($joined, 1)] ?? $customers->firstOrFail();
            $status = $this->status($index, intdiv($minutes, 24 * 60));
            $lines = $this->lines($index, $products);
            $order = Order::query()->create([
                'customer_id' => $customer->id,
                'number' => (string) (10_001 + $index),
                'status' => $status,
                'total' => array_reduce($lines, fn (string $total, array $line): string => bcadd($total, bcmul($line['unit_price'], (string) $line['quantity'], 2), 2), '0'),
                'shipping_country' => $customer->country,
                'placed_at' => $placed,
                'shipped_at' => in_array($status, [OrderStatus::Shipped, OrderStatus::Delivered], true) ? $placed->addHours(26) : null,
                'created_at' => $placed,
                'updated_at' => $placed,
            ]);
            foreach ($lines as $line) {
                $items[] = [...$line, 'order_id' => $order->id, 'created_at' => $placed, 'updated_at' => $placed];
            }
        }
        OrderItem::query()->insert($items);
    }

    /** In order, with more of the records in each day than in the one before. */
    private function minutesAgo(int $index, int $count, int $days): int
    {
        return (int) ($days * (1 - sqrt(($index + 0.5) / $count)) * 24 * 60);
    }

    private function status(int $index, int $days): OrderStatus
    {
        return match (true) {
            $index % 17 === 5 => OrderStatus::Cancelled,
            $days <= 1 => OrderStatus::Pending,
            $days <= 3 => OrderStatus::Processing,
            $days <= 7 => OrderStatus::Shipped,
            default => OrderStatus::Delivered,
        };
    }

    /**
     * @param  Collection<int, Product>  $products
     * @return non-empty-list<array{product_id: int, quantity: int, unit_price: numeric-string}>
     */
    private function lines(int $index, Collection $products): array
    {
        $lines = [];
        $count = 1 + ($index % 3 === 0 ? 1 : 0) + ($index % 7 === 0 ? 1 : 0);
        for ($position = 0; $position < $count; $position++) {
            $product = $products[($index * 7 + $position * 5) % $products->count()] ?? $products->firstOrFail();
            $lines[] = [
                'product_id' => $product->id,
                'quantity' => ($index + $position) % 5 === 0 ? 2 : 1,
                'unit_price' => $product->price,
            ];
        }

        return $lines;
    }
}
