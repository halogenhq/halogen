<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('orders', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('customer_id')->constrained();
            $table->foreignId('user_id')->nullable()->constrained()->nullOnDelete();
            $table->string('number', 20)->unique();
            $table->string('status')->default('pending');
            $table->decimal('total', 10, 2)->index();
            $table->string('shipping_country', 100);
            $table->string('shipping_method')->default('standard');
            $table->boolean('gift_wrap')->default(false);
            $table->time('deliver_after')->nullable();
            $table->text('notes')->nullable();
            $table->timestamp('placed_at')->index();
            $table->timestamp('shipped_at')->nullable();
            $table->bigInteger('lock_version')->default(0);
            $table->timestamps();

            $table->index(['status', 'placed_at']);
        });
    }
};
