//
//  Copyright 2026 Jonathan L Bertoni
//
//  This code is available under the Berkeley 2-Clause, Berkeley 3-clause,
//  and MIT licenses.
//

//!
//! ## Type
//!
//! * Binomial
//!     * Binomial implements a counter for a stream of true-false event values.
//!
//!     * It can be used to keep track of successful vs unsuccessful operations,
//!       for example.
//!
//! ## Example
//!```
//!     use rustics::Rustics;
//!     use rustics::binomial::Binomial;
//!     use rustics::PrintOpts;
//!     use rustics::Units;
//!
//!     // Create a statistic for operations that can fail.
//!
//!     let     test_limit = 20;
//!     let mut binomial   = Binomial::new("test operations counter", &None);
//!
//!     for i in 1..=test_limit {
//!         binomial.record_bin(false);
//!         binomial.record_bin(true );
//!     }
//!
//!     // Print our data.
//!
//!     binomial.print();
//!
//!```

use std::any::Any;

use super::Rustics;
use super::LogHistogramBox;
use super::FloatHistogramBox;
use super::ExportStats;
use super::PrinterBox;
use super::PrinterOption;
use super::PrintOption;
use super::Units;
use super::TimerBox;
use super::printable::Printable;
use super::parse_print_opts;
use super::printer_mut;

/// The Binomial type provides a simple statistic for a binomial
/// distribution.

#[derive(Clone)]
pub struct Binomial {
    name:       String,
    title:      String,
    pass:       i64,
    total:      i64,
    id:         usize,
    printer:    PrinterBox,
    units:      Units,
}

impl Binomial {
    /// Constructs an instance with the given name and optional Printer
    /// instance.

    pub fn new(name: &str, print_opts: &PrintOption) -> Binomial {
        let (printer, title, units, _histo_opts) = parse_print_opts(print_opts, name);

        let name  = String::from(name);
        let pass  = 0;
        let total = 0;
        let id    = usize::MAX;

        Binomial { name, title, pass, total, id, printer, units }
    }

    pub fn set_units(&mut self, units: Units) {
        self.units = units;
    }

    // For testing

    #[cfg(test)]
    pub fn pass(&self) -> u64 {
        self.pass as u64
    }
}

impl Rustics for Binomial {
    fn record_i64(&mut self, _sample: i64) {
        panic!("Rustics::Binomial::record_i64:  Not supported");
    }

    fn record_f64(&mut self, _sample: f64) {
        panic!("Rustics::Binomial::record_f64:  not supported");
    }

    fn record_event(&mut self) {
        panic!("Rustics::Binomial::record_event:  Not supported");
    }

    fn record_event_report(&mut self) -> i64 {
        panic!("Rustics::Binomial::record_event_report:  Not supported");
    }

    fn record_time(&mut self, _sample: i64) {
        panic!("Rustics::Binomial::record_time:  not supported");
    }

    fn record_interval(&mut self, _timer: &mut TimerBox) {
        panic!("Rustics::Binomial::record_interval:  not supported");
    }

    fn record_bin(&mut self, sample:  bool) {
        self.pass  += if sample { 1 } else { 0 };
        self.total += 1;
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn title(&self) -> String {
        self.title.clone()
    }

    fn class(&self) -> &str {
        "binomial"
    }

    fn count(&self) -> u64 {
        self.total as u64
    }

    fn log_mode(&self) -> isize {
        panic!("Rustics::Binomial::log_mode:  not supported");
    }

    fn mean(&self) -> f64 {
        panic!("Rustics::Binomial::mean:  not supported");
    }

    fn standard_deviation(&self) -> f64 {
        panic!("Rustics::Binomial::standard_deviation:  not supported");
    }

    fn variance(&self) -> f64 {
        panic!("Rustics::Binomial::variance:  not supported");
    }

    fn skewness(&self) -> f64 {
        panic!("Rustics::Binomial::skewness:  not supported");
    }

    fn kurtosis(&self) -> f64 {
        panic!("Rustics::Binomial::kurtosis:  not supported");
    }

    fn int_extremes(&self) -> bool {
        false
    }

    fn float_extremes(&self) -> bool {
        false
    }

    fn min_i64(&self) -> i64 {
        panic!("Rustics::Binomial::min_i64:  not supported");
    }

    fn min_f64(&self) -> f64 {
        panic!("Rustics::Binomial::min_f64:  not supported");
    }

    fn max_i64(&self) -> i64 {
        panic!("Rustics::Binomial::max_i64:  not supported");
    }

    fn max_f64(&self) -> f64 {
        panic!("Rustics::Binomial::max_f64:  not supported");
    }

    fn precompute(&mut self) {
    }

    fn clear(&mut self) {
        self.total= 0;
        self.pass = 0;
    }

    fn print(&self) {
        self.print_opts(None, None);
    }

    fn print_opts(&self, printer: PrinterOption, title: Option<&str>) {
        let printer_box =
            if let Some(printer) = printer {
                printer
            } else {
                self.printer.clone()
            };

        let title =
            if let Some(title) = title {
                title
            } else {
                &self.title
            };

        let printer = printer_mut!(printer_box);

        printer.print(title);
        Printable::print_integer_units("Pass",  self.pass,  printer, &self.units);
        Printable::print_integer_units("Total", self.total, printer, &self.units);

        let percentage =
            if self.total > 0 {
                self.pass as f64 / self.total as f64
            } else {
                0.0
            };

        Printable::print_float("Percentage", percentage, printer);
        printer.print("");
    }

    fn set_title(&mut self, title: &str) {
        self.title = String::from(title);
    }

    fn log_histogram(&self) -> Option<LogHistogramBox> {
        None
    }

    fn float_histogram(&self) -> Option<FloatHistogramBox> {
        None
    }

    // For internal use only.

    fn set_id(&mut self, id: usize) {
        self.id = id;
    }

    fn id(&self) -> usize {
        self.id
    }

    fn equals(&self, other: &dyn Rustics) -> bool {
        if let Some(other) = <dyn Any>::downcast_ref::<Binomial>(other.generic()) {
            std::ptr::eq(self, other)
        } else {
            false
        }
    }

    fn generic(&self) -> &dyn Any {
        self as &dyn Any
    }

    fn export_stats(&self) -> ExportStats {
        let n          = self.total as u64;
        let pass       = self.pass as u64;
        let nans       = 0;
        let infinities = 0;
        let min_i64    = i64::MIN;
        let max_i64    = i64::MAX;
        let min_f64    = f64::MIN;
        let max_f64    = f64::MAX;
        let log_mode   = 0;
        let mode_value = 0.0;
        let mean       = 0.0;
        let variance   = 0.0;
        let skewness   = 0.0;
        let kurtosis   = 0.0;
        let units      = self.units.clone();

        let printable =
            Printable {
                n,           nans,     infinities,  min_i64,   max_i64,
                min_f64,     max_f64,  log_mode,    mean,      variance,
                skewness,    kurtosis,    mode_value,  units,  pass
            };

        let log_histogram   = None;
        let float_histogram = None;

        ExportStats { printable, log_histogram, float_histogram }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::running_float::RunningFloat;
    use crate::tests::continuing_box;
    use crate::tests::check_printer_box;
    use crate::PrintOpts;
    use crate::tests::bytes;

    fn test_simple_binomial() {
        let     test_limit  = 20;
        let     test_title  = "Test Binomial";
        let mut binomial    = Binomial::new(test_title, &None);

        assert!(binomial.title() == test_title);
        assert!(binomial.class() == "binomial");

        for _i in 1..=test_limit {
            binomial.record_bin(false);
            binomial.record_bin(true);
        }

        // Now compute what we expect as the total count, and
        // check that against the binomial's value.

        let events = test_limit * 2;
        let pass   = events / 2;

        assert!(binomial.count() == events as u64);
        assert!(binomial.pass()  == pass   as u64);

        // Test the Rustics interface.

        assert!(!binomial.float_extremes());
        assert!(!binomial.int_extremes  ());

        binomial.print();
        binomial.print_opts(None, Some("Option Title"));

        // Check that clear works.

        assert!(binomial.count() != 0);
        assert!(binomial.pass()  != 0);
        binomial.clear();
        assert!(binomial.count() == 0);
        assert!(binomial.pass()  == 0);

        // precompute is a null function.

        binomial.precompute();

        // Take a brief look at the statistics.

        let stats = binomial.export_stats();

        assert!(stats.printable.n     == 0  );
        assert!(stats.printable.mean  == 0.0);

        // Now test set_id.  First, set an id that we can increment.

        binomial.set_id(1);
        let test_id = binomial.id() + 1;
        binomial.set_id(test_id);
        assert!(binomial.id() == test_id);

        // Check the comparison function.

        assert!(binomial.equals(&binomial));

        let binomial2 = Binomial::new("Test Binomial 2", &None);

        assert!(!binomial.equals(&binomial2));

        // Check a false branch in equals() with a RunningFloat.

        let running_float = RunningFloat::new("Float", &None);

        assert!(!binomial.equals(&running_float));
    }

    #[test]
    #[should_panic]
    fn record_f64_panic_test() {
        let mut binomial = Binomial::new("test binomial", &None);

        binomial.record_f64(-1.0);
    }

    #[test]
    #[should_panic]
    fn record_i64_panic_test() {
        let mut binomial = Binomial::new("test binomial", &None);

        binomial.record_i64(-1);
    }

    #[test]
    #[should_panic]
    fn record_event_panic_test() {
        let mut binomial = Binomial::new("test binomial", &None);

        binomial.record_event();
    }

    #[test]
    #[should_panic]
    fn record_event_report_panic_test() {
        let mut binomial = Binomial::new("test binomial", &None);

        binomial.record_event_report();
    }

    #[test]
    #[should_panic]
    fn record_time_panic_test() {
        let mut binomial = Binomial::new("test binomial", &None);

        binomial.record_time(1);
    }

    #[test]
    #[should_panic]
    fn record_interval_panic_test() {
        let mut binomial = Binomial::new("test binomial", &None);
        let mut timer    = continuing_box();

        binomial.record_interval(&mut timer);
    }

    #[test]
    #[should_panic]
    fn log_mode_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.log_mode();
    }

    #[test]
    #[should_panic]
    fn mean_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.mean();
    }

    #[test]
    #[should_panic]
    fn variance_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.variance();
    }

    #[test]
    #[should_panic]
    fn standard_deviation_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.standard_deviation();
    }

    #[test]
    #[should_panic]
    fn skewness_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.skewness();
    }

    #[test]
    #[should_panic]
    fn kurtosis_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.kurtosis();
    }

    #[test]
    #[should_panic]
    fn max_i64_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.max_i64();
    }

    #[test]
    #[should_panic]
    fn min_i64_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.min_i64();
    }

    #[test]
    #[should_panic]
    fn max_f64_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.max_f64();
    }

    #[test]
    #[should_panic]
    fn min_f64_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.min_f64();
    }

    #[test]
    #[should_panic]
    fn log_histogram_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.log_histogram().unwrap();
    }

    #[test]
    #[should_panic]
    fn float_histogram_panic_test() {
        let binomial = Binomial::new("test binomial", &None);
        let _        = binomial.float_histogram().unwrap();
    }

    fn test_print_output() {
        let expected = [
            "Test Binomial",
            "    Pass                    7 ",
            "    Total                  20 ",
            "    Percentage       +3.50000 e-1  ",
            ""
        ];

        let     printer    = Some(check_printer_box(&expected, true, true));
        let     title      = None;
        let     units      = None;
        let     histo_opts = None;
        let     print_opts = Some(PrintOpts { printer, title, units, histo_opts });
        let mut binomial   = Binomial::new("Test Binomial", &print_opts);

        for i in 0..20 {
            let pass = if i % 3 == 0 { true } else { false };
            binomial.record_bin(pass);
        }

        //  Test the units function slightly.

        let expected = [
            "Test Binomial",
            "    Pass                    7 bytes",
            "    Total                  20 bytes",
            "    Percentage       +3.50000 e-1  ",
            ""
        ];

        let     printer    = Some(check_printer_box(&expected, true, true));
        let     title      = None;
        let     units      = None;
        let     histo_opts = None;
        let     print_opts = Some(PrintOpts { printer, title, units, histo_opts });
        let mut binomial   = Binomial::new("Test Binomial", &print_opts);

        for i in 0..20 {
            let pass = if i % 3 == 0 { true } else { false };
            binomial.record_bin(pass);
        }

        let units = bytes();

        binomial.set_units(units.unwrap());

        binomial.print();
    }

    #[test]
    fn run_tests() {
        test_simple_binomial();
        test_print_output  ();
    }
}
