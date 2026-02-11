//! 性能优化模块
//!
//! 提供各种性能优化功能，包括缓存、并行处理和内存优化

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use rayon::prelude::*;

/// 性能计时器
pub struct PerformanceTimer {
    start_time: Instant,
    label: String,
}

impl PerformanceTimer {
    /// 创建新的性能计时器
    pub fn new(label: &str) -> Self {
        Self {
            start_time: Instant::now(),
            label: label.to_string(),
        }
    }

    /// 获取经过的时间（毫秒）
    pub fn elapsed_ms(&self) -> u128 {
        self.start_time.elapsed().as_millis()
    }

    /// 打印经过的时间
    pub fn print_elapsed(&self) {
        println!("PerformanceTimer '{}': {} ms", self.label, self.elapsed_ms());
    }
}

/// 简单的LRU缓存实现
pub struct SimpleCache<K, V> {
    cache: HashMap<K, V>,
    capacity: usize,
}

impl<K, V> SimpleCache<K, V>
where
    K: std::hash::Hash + Eq + Clone,
    V: Clone,
{
    /// 创建新的缓存实例
    pub fn new(capacity: usize) -> Self {
        Self {
            cache: HashMap::new(),
            capacity,
        }
    }

    /// 获取缓存项
    pub fn get(&self, key: &K) -> Option<V> {
        self.cache.get(key).cloned()
    }

    /// 插入缓存项
    pub fn insert(&mut self, key: K, value: V) {
        if self.cache.len() >= self.capacity {
            // 简单的缓存淘汰策略：随机删除一项
            if let Some(random_key) = self.cache.keys().next().cloned() {
                self.cache.remove(&random_key);
            }
        }
        self.cache.insert(key, value);
    }

    /// 检查是否包含键
    pub fn contains_key(&self, key: &K) -> bool {
        self.cache.contains_key(key)
    }

    /// 获取缓存大小
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// 检查缓存是否为空
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }
}

/// 并行几何处理优化器
pub struct ParallelGeometryProcessor;

impl ParallelGeometryProcessor {
    /// 并行处理几何实体列表
    pub fn parallel_process_geometries<T, F, R>(geometries: &[T], processor: F) -> Vec<R>
    where
        T: Sync,
        R: Send,
        F: Fn(&T) -> R + Sync + Send,
    {
        geometries.par_iter().map(processor).collect()
    }

    /// 并行计算多个点到线段的距离
    pub fn parallel_distance_to_segments(
        points: &[(f64, f64)],
        segments: &[((f64, f64), (f64, f64))],
    ) -> Vec<Vec<f64>> {
        points
            .par_iter()
            .map(|&point| {
                segments
                    .iter()
                    .map(|&(start, end)| distance_point_to_segment(point, start, end))
                    .collect()
            })
            .collect()
    }
}

/// 计算点到线段的距离
fn distance_point_to_segment(point: (f64, f64), start: (f64, f64), end: (f64, f64)) -> f64 {
    let length_sq = (end.0 - start.0).powi(2) + (end.1 - start.1).powi(2);
    if length_sq == 0.0 {
        return ((point.0 - start.0).powi(2) + (point.1 - start.1).powi(2)).sqrt();
    }

    let t = ((point.0 - start.0) * (end.0 - start.0) + (point.1 - start.1) * (end.1 - start.1)) / length_sq;
    let t = t.clamp(0.0, 1.0);

    let projection_x = start.0 + t * (end.0 - start.0);
    let projection_y = start.1 + t * (end.1 - start.1);

    ((point.0 - projection_x).powi(2) + (point.1 - projection_y).powi(2)).sqrt()
}

/// 内存池管理器
pub struct MemoryPool<T> {
    pool: Arc<Mutex<Vec<T>>>,
    factory: fn() -> T,
}

impl<T: Clone> MemoryPool<T> {
    /// 创建新的内存池
    pub fn new(factory: fn() -> T, initial_size: usize) -> Self {
        let mut pool = Vec::with_capacity(initial_size);
        for _ in 0..initial_size {
            pool.push(factory());
        }

        Self {
            pool: Arc::new(Mutex::new(pool)),
            factory,
        }
    }

    /// 从池中获取一个对象
    pub fn acquire(&self) -> PooledObject<T> {
        let mut pool = self.pool.lock().unwrap();
        if let Some(obj) = pool.pop() {
            PooledObject {
                obj: Some(obj),
                pool: Arc::clone(&self.pool),
            }
        } else {
            PooledObject {
                obj: Some((self.factory)()),
                pool: Arc::clone(&self.pool),
            }
        }
    }
}

/// 池化的对象包装器
pub struct PooledObject<T> {
    obj: Option<T>,
    pool: Arc<Mutex<Vec<T>>>,
}

impl<T> std::ops::Deref for PooledObject<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.obj.as_ref().unwrap()
    }
}

impl<T> std::ops::DerefMut for PooledObject<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.obj.as_mut().unwrap()
    }
}

impl<T> Drop for PooledObject<T> {
    fn drop(&mut self) {
        if let Some(obj) = self.obj.take() {
            let mut pool = self.pool.lock().unwrap();
            pool.push(obj);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_performance_timer() {
        let timer = PerformanceTimer::new("test_timer");
        std::thread::sleep(std::time::Duration::from_millis(10));
        assert!(timer.elapsed_ms() >= 10);
    }

    #[test]
    fn test_simple_cache() {
        let mut cache = SimpleCache::new(2);
        cache.insert("key1", "value1");
        cache.insert("key2", "value2");

        assert_eq!(cache.get(&"key1"), Some("value1"));
        assert_eq!(cache.get(&"key2"), Some("value2"));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn test_parallel_geometry_processing() {
        let geometries = vec![1, 2, 3, 4, 5];
        let results = ParallelGeometryProcessor::parallel_process_geometries(&geometries, |&x| x * 2);
        
        assert_eq!(results, vec![2, 4, 6, 8, 10]);
    }

    #[test]
    fn test_distance_point_to_segment() {
        let point = (1.0, 1.0);
        let start = (0.0, 0.0);
        let end = (2.0, 0.0);
        
        let distance = distance_point_to_segment(point, start, end);
        assert!((distance - 1.0).abs() < 1e-10);
    }
}