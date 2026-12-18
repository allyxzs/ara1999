//! Hub catalog of family 19xx (1900-1998), embedded from the family plan.
use crate::json::{escape, get_string};

#[derive(Debug, Clone)]
pub struct Entry {
    pub n: u32,
    pub name: &'static str,
    pub function: &'static str,
    pub lang: &'static str,
    pub port: u32,
}

pub const CATALOG: &[(u32, &str, &str, &str, u32)] = &[
    (1900, "Receituário Vivo · Feiras e Mercados", "organiza receitas a partir do que a feira oferece", "Go", 19000),
    (1901, "Seasonal Produce Calendar", "seasonal fruits and vegetables calendar by month and region", "TypeScript", 19010),
    (1902, "Pantry Inventory Keeper", "pantry stock, expiry and shopping-gap keeper", "Python", 19020),
    (1903, "Recipe Scaler Lab", "scale recipes by servings with unit conversion", "Rust", 19030),
    (1904, "Ingredient Substitution Guide", "ingredient substitutions with ratio and flavor notes", "Go", 19040),
    (1905, "Knife Skills Notebook", "knife cuts, grip and sharpening practice notebook", "TypeScript", 19050),
    (1906, "Fermentation Logbook", "ferments log with salt ratio, temperature and tasting notes", "Python", 19060),
    (1907, "Sourdough Starter Tracker", "sourdough starter feeding, rise and bake planner", "Rust", 19070),
    (1908, "Bread Baking Planner", "bread dough hydration, proofing and bake schedule planner", "Go", 19080),
    (1909, "Pizza Dough Lab", "pizza dough hydration, fermentation and topping planner", "TypeScript", 19090),
    (1910, "Pasta Making Notebook", "fresh pasta ratios, shapes and drying notebook", "Python", 19100),
    (1911, "Rice and Grains Guide", "rice and grains water ratios and resting guide", "Rust", 19110),
    (1912, "Beans and Legumes Planner", "soaking, pressure cooking and seasoning planner for legumes", "Go", 19120),
    (1913, "Spice Blend Builder", "spice blends by cuisine with heat and aroma balance", "TypeScript", 19130),
    (1914, "Herb Garden Kitchen Planner", "kitchen herb planting, harvest and preservation planner", "Python", 19140),
    (1915, "Sauce Emulsion Lab", "emulsions, vinaigrettes and pan sauces laboratory", "Rust", 19150),
    (1916, "Soup and Stock Builder", "stock, broth and soup building with leftovers planner", "Go", 19160),
    (1917, "Grilling and Fire Notebook", "grill temperatures, cuts and resting notebook", "TypeScript", 19170),
    (1918, "Smoking and Barbecue Planner", "low-and-slow smoking times, wood and rub planner", "Python", 19180),
    (1919, "Seafood Freshness Guide", "fish and seafood selection, storage and cooking guide", "Rust", 19190),
    (1920, "Meat Cuts Atlas", "meat cuts, cooking methods and doneness atlas", "Go", 19200),
    (1921, "Cheese Board Builder", "cheese board balance, pairings and serving planner", "TypeScript", 19210),
    (1922, "Coffee Brewing Lab", "coffee ratio, grind and extraction brewing laboratory", "Python", 19220),
    (1923, "Tea Ceremony Notebook", "tea types, water temperature and steeping notebook", "Rust", 19230),
    (1924, "Wine Pairing Notebook", "food and wine pairing notebook with serving temperatures", "Go", 19240),
    (1925, "Beer Styles Explorer", "beer styles, bitterness and food pairing explorer", "TypeScript", 19250),
    (1926, "Cocktail Balance Lab", "cocktail balance of sweet, sour, bitter and dilution lab", "Python", 19260),
    (1927, "Mocktail and Juice Builder", "alcohol-free drinks and juice blends builder", "Rust", 19270),
    (1928, "Chocolate Tasting Notebook", "chocolate origins, cacao percentage and tasting notebook", "Go", 19280),
    (1929, "Dessert Plating Planner", "dessert components, textures and plating planner", "TypeScript", 19290),
    (1930, "Cake Decorating Notebook", "cake layers, fillings and decorating techniques notebook", "Python", 19300),
    (1931, "Ice Cream Churn Lab", "ice cream base ratios, flavors and churn planner", "Rust", 19310),
    (1932, "Preserves and Jam Planner", "jam, jelly and preserves ratios with pectin planner", "Go", 19320),
    (1933, "Pickling Lab", "quick pickles brine ratios and flavor combinations lab", "TypeScript", 19330),
    (1934, "Drying and Dehydrating Guide", "drying fruits, herbs and jerky safety guide", "Python", 19340),
    (1935, "Freezer Meal Planner", "freezer meals, labeling and thawing planner", "Rust", 19350),
    (1936, "Meal Prep Week Planner", "weekly meal prep with shopping and storage planner", "Go", 19360),
    (1937, "Budget Grocery Planner", "grocery budget planner with price-per-unit comparisons", "TypeScript", 19370),
    (1938, "Food Waste Rescue Planner", "rescue leftovers and scraps into meals planner", "Python", 19380),
    (1939, "Compost Kitchen Notebook", "kitchen scraps and compost balance notebook", "Rust", 19390),
    (1940, "Farmers Market Trip Planner", "market list by stall, season and budget planner", "Go", 19400),
    (1941, "Community Supported Agriculture Box Planner", "CSA box contents to weekly menu planner", "TypeScript", 19410),
    (1942, "Home Garden Harvest Planner", "harvest timing and kitchen use planner for home gardens", "Python", 19420),
    (1943, "Seed to Plate Notebook", "seed saving and variety tasting notebook", "Rust", 19430),
    (1944, "Brazilian Regional Cuisine Atlas", "Brazilian regional dishes and ingredients atlas", "Go", 19440),
    (1945, "Northeast Brazil Flavors Notebook", "acaraje, baiao and sertao ingredients notebook", "TypeScript", 19450),
    (1946, "Amazon Ingredients Explorer", "Amazonian fruits, fish and manioc explorer", "Python", 19460),
    (1947, "Manioc and Cassava Guide", "cassava flour, tucupi and manioc preparations guide", "Rust", 19470),
    (1948, "Corn and Maize Traditions", "corn dishes from pamonha to polenta traditions notebook", "Go", 19480),
    (1949, "Feijoada Gathering Planner", "feijoada components, sides and gathering planner", "TypeScript", 19490),
    (1950, "Churrasco Gathering Planner", "Brazilian barbecue cuts, sides and timing planner", "Python", 19500),
    (1951, "Street Food Atlas", "street foods of the world atlas with origin notes", "Rust", 19510),
    (1952, "Food Truck Menu Planner", "food truck menu costing and prep planner", "Go", 19520),
    (1953, "Bakery Production Planner", "bakery production schedule and dough planner", "TypeScript", 19530),
    (1954, "Restaurant Menu Engineering Lab", "menu pricing, popularity and margin laboratory", "Python", 19540),
    (1955, "Kitchen Brigade Notebook", "kitchen roles, stations and service notebook", "Rust", 19550),
    (1956, "Food Safety Temperature Log", "cooking and storage temperature log with danger zone", "Go", 19560),
    (1957, "Allergen Kitchen Planner", "allergen separation and labeling planner for kitchens", "TypeScript", 19570),
    (1958, "Gluten-Free Baking Lab", "gluten-free flour blends and baking laboratory", "Python", 19580),
    (1959, "Plant-Based Protein Planner", "plant protein sources and balanced plate planner", "Rust", 19590),
    (1960, "Mediterranean Diet Notebook", "Mediterranean eating pattern and pantry notebook", "Go", 19600),
    (1961, "Japanese Home Cooking Notebook", "dashi, rice and Japanese home dishes notebook", "TypeScript", 19610),
    (1962, "Korean Banchan Planner", "kimchi, banchan and Korean table planner", "Python", 19620),
    (1963, "Indian Curry Spice Notebook", "curry bases, tempering and regional Indian dishes notebook", "Rust", 19630),
    (1964, "Thai Flavor Balance Lab", "sweet sour salty hot balance in Thai cooking lab", "Go", 19640),
    (1965, "Mexican Salsa and Tortilla Lab", "salsas, tortillas and taco assembly laboratory", "TypeScript", 19650),
    (1966, "Italian Regional Pasta Atlas", "Italian regional pasta shapes and sauces atlas", "Python", 19660),
    (1967, "French Mother Sauces Notebook", "five mother sauces and derivatives notebook", "Rust", 19670),
    (1968, "Middle Eastern Mezze Planner", "mezze spreads, breads and salads planner", "Go", 19680),
    (1969, "African Cuisine Explorer", "West and East African dishes and ingredients explorer", "TypeScript", 19690),
    (1970, "Andean Ingredients Notebook", "quinoa, potatoes and Andean ingredients notebook", "Python", 19700),
    (1971, "Fermented Drinks Lab", "kombucha, kefir and tepache fermentation laboratory", "Rust", 19710),
    (1972, "Vinegar Making Notebook", "vinegar mother, acidity and flavored vinegars notebook", "Go", 19720),
    (1973, "Olive Oil Tasting Notebook", "olive oil grades, tasting and storage notebook", "TypeScript", 19730),
    (1974, "Honey and Bee Products Guide", "honey varieties, crystallization and pairing guide", "Python", 19740),
    (1975, "Mushroom Foraging Safety Notebook", "mushroom identification safety notebook, never eat wild finds on app advice", "Rust", 19750),
    (1976, "Edible Flowers Guide", "edible flowers identification and use guide with cautions", "Go", 19760),
    (1977, "Citrus Season Planner", "citrus varieties, zest and preservation planner", "TypeScript", 19770),
    (1978, "Tropical Fruit Atlas", "tropical fruits ripeness and preparation atlas", "Python", 19780),
    (1979, "Apple and Orchard Notebook", "apple varieties, storage and orchard notebook", "Rust", 19790),
    (1980, "Grape Harvest Notebook", "grape varieties, ripeness and harvest notebook", "Go", 19800),
    (1981, "Salt and Seasoning Lab", "salt types, seasoning timing and finishing lab", "TypeScript", 19810),
    (1982, "Umami Flavor Explorer", "umami sources and savory depth explorer", "Python", 19820),
    (1983, "Texture and Mouthfeel Lab", "crisp, creamy, chewy texture design laboratory", "Rust", 19830),
    (1984, "Food Photography Planner", "food photo styling, light and shot list planner", "Go", 19840),
    (1985, "Recipe Writing Studio", "write clear recipes with yield, timing and steps studio", "TypeScript", 19850),
    (1986, "Cookbook Collection Organizer", "cookbook collection, favorites and cooking log organizer", "Python", 19860),
    (1987, "Family Recipe Archive", "archive family recipes with stories and scans notes", "Rust", 19870),
    (1988, "Kids Cooking Planner", "age-appropriate cooking tasks and safety planner for kids", "Go", 19880),
    (1989, "Cooking Class Planner", "cooking class menu, stations and timing planner", "TypeScript", 19890),
    (1990, "Picnic and Outdoor Cooking Planner", "picnic menu, cooler safety and outdoor cooking planner", "Python", 19900),
    (1991, "Campfire Cooking Notebook", "campfire meals, coals and cast iron notebook", "Rust", 19910),
    (1992, "Slow Cooker and Pressure Cooker Lab", "slow and pressure cooker timing conversion laboratory", "Go", 19920),
    (1993, "Air Fryer Conversion Lab", "oven to air fryer time and temperature conversion lab", "TypeScript", 19930),
    (1994, "Sous Vide Notebook", "sous vide time and temperature notebook with safety notes", "Python", 19940),
    (1995, "Food Origins Timeline", "history and origin journeys of foods timeline", "Rust", 19950),
    (1996, "Breakfast and Brunch Planner", "breakfast and brunch menu, eggs and timing planner", "Go", 19960),
    (1997, "Holiday Feast Planner", "holiday feast menu, oven schedule and leftovers planner", "TypeScript", 19970),
    (1998, "Food Glossary Trilingual", "trilingual food and cooking glossary EN PT ES", "Python", 19980)
];

#[derive(Debug, Clone)]
pub struct SearchInput { pub query: String, pub lang: String }

#[derive(Debug, Clone)]
pub struct Summary {
    pub entries: Vec<Entry>,
    pub count: usize,
    pub go: usize,
    pub typescript: usize,
    pub python: usize,
    pub rust: usize,
}

pub fn all_entries() -> Vec<Entry> {
    CATALOG.iter()
        .map(|&(n, name, function, lang, port)| Entry { n, name, function, lang, port })
        .collect()
}

pub fn demo_input() -> SearchInput {
    SearchInput { query: String::new(), lang: String::new() }
}

pub fn parse_input(src: &str) -> Result<SearchInput, String> {
    Ok(SearchInput {
        query: get_string(src, "query").unwrap_or_default(),
        lang: get_string(src, "lang").unwrap_or_default(),
    })
}

pub fn search_catalog(input: &SearchInput) -> Result<Summary, String> {
    let lang = input.lang.trim();
    if !lang.is_empty()
        && !["Go", "TypeScript", "Python", "Rust"].iter().any(|l| l.eq_ignore_ascii_case(lang))
    {
        return Err(format!("unknown lang: {}", input.lang));
    }
    let q = input.query.trim().to_lowercase();
    let entries: Vec<Entry> = all_entries().into_iter().filter(|e| {
        (lang.is_empty() || e.lang.eq_ignore_ascii_case(lang))
            && (q.is_empty()
                || e.name.to_lowercase().contains(&q)
                || e.function.to_lowercase().contains(&q)
                || e.n.to_string().contains(&q)
                || format!("ara{}", e.n).contains(&q))
    }).collect();
    let all = all_entries();
    let count_lang = |l: &str| all.iter().filter(|e| e.lang == l).count();
    Ok(Summary {
        count: entries.len(),
        entries,
        go: count_lang("Go"),
        typescript: count_lang("TypeScript"),
        python: count_lang("Python"),
        rust: count_lang("Rust"),
    })
}

pub fn entry_link(n: u32) -> String {
    format!("https://github.com/allyxzs/ara{}", n)
}

pub fn result_json(s: &Summary) -> String {
    let entries: Vec<String> = s.entries.iter().map(|e| format!(
        "{{\"n\":{},\"name\":\"{}\",\"function\":\"{}\",\"lang\":\"{}\",\"port\":{},\"link\":\"{}\"}}",
        e.n, escape(e.name), escape(e.function), e.lang, e.port, entry_link(e.n))).collect();
    format!(
        "{{\"count\":{},\"total\":99,\"by_language\":{{\"Go\":{},\"TypeScript\":{},\"Python\":{},\"Rust\":{}}},\"entries\":[{}]}}",
        s.count, s.go, s.typescript, s.python, s.rust, entries.join(","))
}

pub fn result_json_pretty(s: &Summary) -> String {
    let entries: Vec<String> = s.entries.iter().map(|e| format!(
        "    {{\"n\": {}, \"name\": \"{}\", \"function\": \"{}\", \"lang\": \"{}\", \"port\": {}, \"link\": \"{}\"}}",
        e.n, escape(e.name), escape(e.function), e.lang, e.port, entry_link(e.n))).collect();
    format!(
        "{{\n  \"count\": {},\n  \"total\": 99,\n  \"by_language\": {{\"Go\": {}, \"TypeScript\": {}, \"Python\": {}, \"Rust\": {}}},\n  \"entries\": [\n{}\n  ]\n}}",
        s.count, s.go, s.typescript, s.python, s.rust, entries.join(",\n"))
}
