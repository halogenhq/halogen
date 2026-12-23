<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('products', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('category_id')->index()->constrained();
            $table->string('name')->index();
            $table->string('slug')->unique();
            $table->string('sku', 32)->unique();
            $table->json('summary')->nullable();
            $table->text('description')->nullable();
            $table->decimal('price', 10, 2)->index();
            $table->decimal('cost', 10, 2)->nullable();
            $table->integer('stock')->default(0)->index();
            $table->json('stock_levels')->nullable();
            $table->string('status')->default('draft')->index();
            $table->boolean('featured')->default(false);
            $table->json('images')->nullable();
            $table->json('colors')->nullable();
            $table->text('keywords')->nullable();
            $table->json('specifications')->nullable();
            $table->text('structured_data')->nullable();
            $table->decimal('sale_price', 10, 2)->nullable();
            $table->timestamp('sale_starts_at')->nullable();
            $table->timestamp('sale_ends_at')->nullable();
            $table->string('manual')->nullable();
            $table->string('manual_name')->nullable();
            $table->timestamps();
            $table->softDeletes();
        });
    }
};
